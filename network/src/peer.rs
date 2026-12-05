use crate::SupportProtocols;
use crate::network_group::Group;
use crate::{
    ProtocolId, ProtocolVersion, RawSessionType, multiaddr::Multiaddr, protocols::identify::Flags,
};
use kryvon_systemtime::{Duration, Instant};
use p2p::SessionId;
use std::collections::HashMap;

const PEER_TIP_REQUEST_INTERVAL: Duration = Duration::from_secs(15);
const PEER_TIP_MAX_AGE: Duration = Duration::from_secs(60);

/// Peer info from identify protocol message
#[derive(Clone, Debug)]
pub struct PeerIdentifyInfo {
    /// Node version
    pub client_version: String,
    /// Node flags
    pub flags: Flags,
}

/// Indicates the session type
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum SessionType {
    /// Representing yourself as the active party means that you are the client side
    Outbound,
    /// Representing yourself as a passive recipient means that you are the server side
    Inbound,
    /// We use block-relay-only connections to help prevent against partition
    /// attacks. By not relaying transactions or addresses, these connections
    /// are harder to detect by a third party, thus helping obfuscate the
    /// network topology.
    BlockRelayOnly,
}

/// RawSessionType only covers Inbound and Outbound,
/// and that BlockRelayOnly is explicitly set during peer registration.
impl From<RawSessionType> for SessionType {
    #[inline]
    fn from(ty: RawSessionType) -> Self {
        match ty {
            RawSessionType::Outbound => SessionType::Outbound,
            RawSessionType::Inbound => SessionType::Inbound,
        }
    }
}

impl SessionType {
    /// is outbound
    pub fn is_outbound(&self) -> bool {
        matches!(self, SessionType::Outbound)
    }

    /// is inbound
    pub fn is_inbound(&self) -> bool {
        matches!(self, SessionType::Inbound)
    }

    /// is block_relay_only
    pub fn is_block_relay_only(&self) -> bool {
        matches!(self, SessionType::BlockRelayOnly)
    }
}

/// Peer info
#[derive(Clone, Debug)]
pub struct Peer {
    /// Peer address
    pub connected_addr: Multiaddr,
    /// Peer listen addresses
    pub listened_addrs: Vec<Multiaddr>,
    /// Peer info from identify protocol message
    pub identify_info: Option<PeerIdentifyInfo>,
    /// Ping/Pong message last received time
    pub last_ping_protocol_message_received_at: Option<Instant>,
    /// ping pong rtt
    pub ping_rtt: Option<Duration>,
    /// Indicates whether it is a probe connection of the fleer protocol
    pub is_feeler: bool,
    /// Peer connected time
    pub connected_time: Instant,
    /// Session id
    pub session_id: SessionId,
    /// Session type, Inbound or Outbound
    pub session_type: SessionType,
    /// Opened protocols on this session
    pub protocols: HashMap<ProtocolId, ProtocolVersion>,
    /// Whether a whitelist
    pub is_whitelist: bool,
    /// Whether the remote peer is a light client, and it subscribes the chain state.
    pub if_lightclient_subscribed: bool,
    last_tip_request: Option<Instant>,
    reported_tip: Option<(u64, Instant)>,
}

impl Peer {
    /// Init session info
    pub fn new(
        session_id: SessionId,
        session_type: SessionType,
        connected_addr: Multiaddr,
        is_whitelist: bool,
    ) -> Self {
        Peer {
            connected_addr,
            listened_addrs: Vec::new(),
            identify_info: None,
            ping_rtt: None,
            last_ping_protocol_message_received_at: None,
            connected_time: Instant::now(),
            is_feeler: false,
            session_id,
            session_type,
            protocols: HashMap::with_capacity_and_hasher(1, Default::default()),
            is_whitelist,
            if_lightclient_subscribed: false,
            last_tip_request: None,
            reported_tip: None,
        }
    }

    pub(crate) fn request_tip(&mut self, now: Instant) -> bool {
        if !self
            .protocols
            .contains_key(&SupportProtocols::Sync.protocol_id())
            || !self
                .protocols
                .contains_key(&SupportProtocols::LightClient.protocol_id())
            || self
                .last_tip_request
                .is_some_and(|last| now.saturating_duration_since(last) < PEER_TIP_REQUEST_INTERVAL)
        {
            return false;
        }
        self.last_tip_request = Some(now);
        true
    }

    /// Record the peer's response to a recent request for its tip.
    pub fn record_reported_tip(&mut self, number: u64, now: Instant) {
        if self.last_tip_request.is_some_and(|requested| {
            now.saturating_duration_since(requested) < PEER_TIP_REQUEST_INTERVAL
                && self
                    .reported_tip
                    .is_none_or(|(_, received)| received < requested)
        }) {
            self.reported_tip = Some((number, now));
        }
    }

    /// Return a recent tip number reported by this peer.
    pub fn reported_tip_number(&self, now: Instant) -> Option<u64> {
        self.reported_tip
            .filter(|(_, received)| now.saturating_duration_since(*received) < PEER_TIP_MAX_AGE)
            .map(|(number, _)| number)
    }

    /// Whether outbound session
    pub fn is_outbound(&self) -> bool {
        self.session_type.is_outbound()
    }

    /// Whether inbound session
    pub fn is_inbound(&self) -> bool {
        self.session_type.is_inbound()
    }

    /// Whether block_re session
    pub fn is_block_relay_only(&self) -> bool {
        self.session_type.is_block_relay_only()
    }

    /// Get net group
    pub fn network_group(&self) -> Group {
        (&self.connected_addr).into()
    }

    /// Opened protocol version
    pub fn protocol_version(&self, protocol_id: ProtocolId) -> Option<ProtocolVersion> {
        self.protocols.get(&protocol_id).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reported_tip_requires_an_active_request_and_expires() {
        let now = Instant::now();
        let mut peer = Peer::new(
            1.into(),
            SessionType::Inbound,
            "/ip4/127.0.0.1/tcp/8115".parse().unwrap(),
            false,
        );
        peer.record_reported_tip(7, now);
        assert_eq!(peer.reported_tip_number(now), None);
        peer.protocols
            .insert(SupportProtocols::LightClient.protocol_id(), "1".to_owned());
        assert!(!peer.request_tip(now));
        peer.protocols
            .insert(SupportProtocols::Sync.protocol_id(), "1".to_owned());
        assert!(peer.request_tip(now));
        assert!(!peer.request_tip(now));
        peer.record_reported_tip(7, now);
        peer.record_reported_tip(9, now);
        assert_eq!(peer.reported_tip_number(now), Some(7));

        let next = now + PEER_TIP_REQUEST_INTERVAL;
        assert!(peer.request_tip(next));
        peer.record_reported_tip(0, next);
        assert_eq!(peer.reported_tip_number(next), Some(0));
        assert_eq!(peer.reported_tip_number(next + PEER_TIP_MAX_AGE), None);
    }
}
