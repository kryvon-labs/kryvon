use crate::Node;
use crate::utils::{TempPathBuf, find_available_port, message_name};
use kryvon_app_config::NetworkConfig;
use kryvon_async_runtime::{Runtime, new_global_runtime};
use kryvon_chain_spec::consensus::Consensus;
use kryvon_channel::{self as channel, Receiver, RecvTimeoutError, Sender, unbounded};
use kryvon_logger::info;
use kryvon_network::{
    Flags, KRYVONProtocol, KRYVONProtocolContext, KRYVONProtocolHandler, NetworkController,
    NetworkService, NetworkState, PeerId, PeerIndex, ProtocolId, SupportProtocols, async_trait,
    bytes::Bytes, extract_peer_id, network::TransportType,
};
use kryvon_util::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

pub type NetMessage = (PeerIndex, ProtocolId, Bytes);

pub struct Net {
    p2p_port: u16,
    protocols: Vec<SupportProtocols>,
    controller: NetworkController,
    register_rx: Receiver<(PeerId, PeerIndex, Receiver<NetMessage>)>,
    receivers: HashMap<String, (PeerIndex, Receiver<NetMessage>)>,
    // _async_runtime MUST be declared before _working_dir
    // to ensure the runtime stops and releases file handles
    // before the TempDir attempts to clean up.
    _async_runtime: Runtime,
    _working_dir: TempPathBuf,
}

impl Net {
    pub fn new(spec_name: &str, consensus: &Consensus, protocols: Vec<SupportProtocols>) -> Self {
        assert!(
            !protocols.is_empty(),
            "Net cannot initialize with empty protocols"
        );
        let p2p_port = find_available_port();
        let working_dir = TempPathBuf::new(spec_name, "net");

        let p2p_listen = format!("/ip4/127.0.0.1/tcp/{p2p_port}").parse().unwrap();
        let network_state = Arc::new(
            NetworkState::from_config(NetworkConfig {
                listen_addresses: vec![p2p_listen],
                path: working_dir.to_path_buf(),
                max_peers: 128,
                max_outbound_peers: 128,
                discovery_local_address: true,
                ping_interval_secs: 15,
                ping_timeout_secs: 20,
                ..Default::default()
            })
            .unwrap(),
        );
        let (register_tx, register_rx) = channel::unbounded();
        let protocol_handler = DummyProtocolHandler::new(register_tx);
        let kryvon_protocols = protocols
            .iter()
            .map(|protocol| {
                KRYVONProtocol::new_with_support_protocol(
                    protocol.to_owned(),
                    Box::new(protocol_handler.clone()),
                    Arc::clone(&network_state),
                )
            })
            .collect();
        let (async_handle, _handle_recv, async_runtime) = new_global_runtime(None);
        let controller = NetworkService::new(
            Arc::clone(&network_state),
            kryvon_protocols,
            Vec::new(),
            (
                consensus.identify_name(),
                "0.1.0".to_string(),
                Flags::COMPATIBILITY,
            ),
            TransportType::Tcp,
        )
        .start(&async_handle)
        .unwrap();
        Self {
            p2p_port,
            protocols,
            controller,
            register_rx,
            receivers: Default::default(),
            _async_runtime: async_runtime,
            _working_dir: working_dir,
        }
    }

    pub fn p2p_listen(&self) -> String {
        format!("/ip4/127.0.0.1/tcp/{}", self.p2p_port)
    }

    pub fn p2p_address(&self) -> String {
        format!(
            "/ip4/127.0.0.1/tcp/{}/p2p/{}",
            self.p2p_port,
            self.node_id()
        )
    }

    pub fn node_id(&self) -> String {
        self.controller().node_id()
    }

    pub fn controller(&self) -> &NetworkController {
        &self.controller
    }

    pub fn connect(&mut self, node: &Node) {
        let address = node.p2p_address().parse().unwrap();
        let endpoint_id = extract_peer_id(&address).unwrap();
        self.controller().add_node(address);

        let mut n_protocols_connected = 0;
        while let Ok(connected) = self.register_rx.recv_timeout(Duration::from_secs(60)) {
            let (connected_endpoint, peer_index, receiver) = connected;
            if connected_endpoint != endpoint_id {
                continue;
            }
            n_protocols_connected += 1;
            if n_protocols_connected == 1 {
                self.receivers
                    .insert(node.node_id(), (peer_index, receiver));
            }
            if n_protocols_connected == self.protocols.len() {
                return;
            }
        }
        panic!("timeout to connect to {}", node.p2p_address());
    }

    pub fn connect_uncheck(&self, node: &Node) {
        self.controller()
            .add_node(node.p2p_address().parse().unwrap());
    }

    pub fn send(&self, node: &Node, protocol: SupportProtocols, data: Bytes) {
        let node_id = node.node_id();
        let protocol_id = protocol.protocol_id();
        let peer_index = self
            .receivers
            .get(&node_id)
            .map(|(peer_index, _)| *peer_index)
            .unwrap_or_else(|| panic!("not connected peer {}", node.p2p_address()));
        self.controller()
            .send_message_to(peer_index, protocol_id, data)
            .expect("Send message to p2p network failed");
    }

    pub fn receive_timeout(
        &self,
        node: &Node,
        timeout: Duration,
    ) -> Result<NetMessage, RecvTimeoutError> {
        let node_id = node.node_id();
        let (peer_index, receiver) = self
            .receivers
            .get(&node_id)
            .unwrap_or_else(|| panic!("not connected peer {}", node.p2p_address()));
        let net_message = receiver.recv_timeout(timeout)?;
        info!(
            "Net received from peer-{}, message_name: {}",
            peer_index,
            message_name(&net_message.2)
        );
        Ok(net_message)
    }

    pub fn should_receive<Predicate>(&self, node: &Node, predicate: Predicate) -> bool
    where
        Predicate: Fn(&Bytes) -> bool,
    {
        self.should_receive_within(node, Duration::from_secs(30), predicate)
    }

    pub fn should_receive_within(
        &self,
        node: &Node,
        timeout: Duration,
        predicate: impl Fn(&Bytes) -> bool,
    ) -> bool {
        let start = std::time::Instant::now();
        while let Some(remaining) = timeout.checked_sub(start.elapsed()) {
            let Ok((_, _, data)) = self.receive_timeout(node, remaining) else {
                break;
            };
            if predicate(&data) {
                return true;
            }
        }
        false
    }
}

pub struct DummyProtocolHandler {
    // When a new peer connects, register to notice outside controller.
    register_tx: Sender<(PeerId, PeerIndex, Receiver<NetMessage>)>,

    // #{peer_id => receiver}
    // It is shared between multiple protocol handlers.
    senders: Arc<Mutex<HashMap<PeerIndex, Sender<NetMessage>>>>,
}

impl Clone for DummyProtocolHandler {
    fn clone(&self) -> Self {
        DummyProtocolHandler {
            register_tx: self.register_tx.clone(),
            senders: Arc::clone(&self.senders),
        }
    }
}

impl DummyProtocolHandler {
    fn new(register_tx: Sender<(PeerId, PeerIndex, Receiver<NetMessage>)>) -> Self {
        Self {
            register_tx,
            senders: Arc::new(Mutex::new(Default::default())),
        }
    }
}

#[async_trait]
impl KRYVONProtocolHandler for DummyProtocolHandler {
    async fn init(&mut self, _nc: Arc<dyn KRYVONProtocolContext + Sync>) {}

    async fn connected(
        &mut self,
        nc: Arc<dyn KRYVONProtocolContext + Sync>,
        peer_index: PeerIndex,
        _version: &str,
    ) {
        let peer = nc.get_peer(peer_index).unwrap();
        let endpoint_id = extract_peer_id(&peer.connected_addr).unwrap();
        let (sender, receiver) = unbounded();
        let mut senders = self.senders.lock();
        senders.entry(peer_index).or_insert(sender);
        let _ = self.register_tx.send((endpoint_id, peer_index, receiver));
    }

    async fn disconnected(
        &mut self,
        _nc: Arc<dyn KRYVONProtocolContext + Sync>,
        peer_index: PeerIndex,
    ) {
        self.senders.lock().remove(&peer_index);
    }

    async fn received(
        &mut self,
        nc: Arc<dyn KRYVONProtocolContext + Sync>,
        peer_index: PeerIndex,
        data: Bytes,
    ) {
        if let Some(sender) = self.senders.lock().get(&peer_index) {
            let _ = sender.send((peer_index, nc.protocol_id(), data)).unwrap();
        }
    }
}
