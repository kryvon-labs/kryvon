use futures::future::Future;
use kryvon_chain::{ChainController, ChainServiceScope};
use kryvon_chain_spec::consensus::{Consensus, ConsensusBuilder};
use kryvon_constant::sync::{
    CHAIN_SYNC_TIMEOUT, EVICTION_HEADERS_RESPONSE_TIME, MAX_LOCATOR_SIZE, MAX_TIP_AGE,
};
use kryvon_error::InternalErrorKind;
use kryvon_network::{
    Behaviour, KRYVONProtocolContext, Peer, PeerId, PeerIndex, ProtocolId, SessionType,
    TargetSession, async_trait, bytes::Bytes,
};
use kryvon_reward_calculator::RewardCalculator;
use kryvon_shared::types::HeaderIndex;
use kryvon_shared::{Shared, SharedBuilder};
use kryvon_store::ChainStore;
use kryvon_systemtime::unix_time_as_millis;
use kryvon_test_chain_utils::always_success_cellbase;
use kryvon_types::{
    U256,
    core::{BlockBuilder, BlockNumber, BlockView, EpochExt, HeaderView, TransactionView},
    packed::{self, Byte32, SendBlockBuilder, SendHeadersBuilder},
    prelude::*,
    utilities::difficulty_to_compact,
};
use kryvon_util::Mutex;
use kryvon_verification_traits::Switch;
use std::{
    collections::{HashMap, HashSet},
    ops::Deref,
    pin::Pin,
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use crate::{
    Status, StatusCode, SyncShared,
    synchronizer::{
        BlockFetcher, BlockProcess, GetBlocksProcess, GetHeadersProcess, HeadersProcess,
        Synchronizer,
    },
    types::{HeadersSyncController, IBDState, PeerState},
};

fn start_chain(consensus: Option<Consensus>) -> (ChainServiceScope, Shared, Synchronizer) {
    let mut builder = SharedBuilder::with_temp_db();

    let consensus = consensus.unwrap_or_default();
    builder = builder.consensus(consensus);

    let (shared, mut pack) = builder.build().unwrap();

    let chain = ChainServiceScope::new(pack.take_chain_services_builder());

    while chain
        .chain_controller()
        .is_verifying_unverified_blocks_on_startup()
    {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    let sync_shared = Arc::new(SyncShared::new(
        shared.clone(),
        Default::default(),
        pack.take_relay_tx_receiver(),
    ));
    let synchronizer = Synchronizer::new(chain.chain_controller().clone(), sync_shared);

    (chain, shared, synchronizer)
}

fn create_cellbase(
    shared: &Shared,
    parent_header: &HeaderView,
    number: BlockNumber,
) -> TransactionView {
    let (_, reward) = RewardCalculator::new(shared.consensus(), shared.snapshot().as_ref())
        .block_reward_to_finalize(parent_header)
        .unwrap();

    always_success_cellbase(number, reward.total, shared.consensus())
}

fn gen_block(
    shared: &Shared,
    parent_header: &HeaderView,
    epoch: &EpochExt,
    nonce: u128,
) -> BlockView {
    let now = 1 + parent_header.timestamp();
    let number = parent_header.number() + 1;
    let cellbase = create_cellbase(shared, parent_header, number);
    let chain_root = shared
        .snapshot()
        .chain_root_mmr(parent_header.number())
        .get_root()
        .expect("chain root_mmr");
    let bytes = chain_root.calc_mmr_hash().as_bytes().into();

    BlockBuilder::default()
        .transaction(cellbase)
        .parent_hash(parent_header.hash())
        .timestamp(now)
        .epoch(epoch.number_with_fraction(number))
        .number(number)
        .compact_target(epoch.compact_target())
        .nonce(nonce)
        
        .extension(Some(bytes))
        .build()
}

fn insert_block(
    chain_controller: &ChainController,
    shared: &Shared,
    nonce: u128,
    number: BlockNumber,
) {
    let snapshot = shared.snapshot();
    let parent = snapshot
        .get_block_header(&snapshot.get_block_hash(number - 1).unwrap())
        .unwrap();
    let epoch = snapshot
        .consensus()
        .next_epoch_ext(&parent, &snapshot.borrow_as_data_loader())
        .unwrap()
        .epoch();

    let block = gen_block(shared, &parent, &epoch, nonce);

    chain_controller
        .blocking_process_block_with_switch(Arc::new(block), Switch::DISABLE_EXTENSION)
        .expect("process block ok");
}

include!("functions/locators.rs");

fn mock_peer_info() -> Peer {
    Peer::new(
        0.into(),
        SessionType::Outbound,
        format!("/ip4/127.0.0.1/tcp/42/p2p/{}", PeerId::random().to_base58())
            .parse()
            .expect("parse multiaddr"),
        false,
    )
}

fn mock_header_index(total_difficulty: u64) -> HeaderIndex {
    HeaderIndex::new(0, Default::default(), U256::from(total_difficulty))
}

#[async_trait]
impl KRYVONProtocolContext for DummyNetworkContext {
    // Interact with underlying p2p service
    async fn set_notify(
        &self,
        _interval: Duration,
        _token: u64,
    ) -> Result<(), kryvon_network::Error> {
        unimplemented!();
    }

    async fn remove_notify(&self, _token: u64) -> Result<(), kryvon_network::Error> {
        unimplemented!()
    }
    async fn async_future_task(
        &self,
        _task: Pin<Box<dyn Future<Output = ()> + 'static + Send>>,
        _blocking: bool,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }

    async fn async_quick_send_message(
        &self,
        proto_id: ProtocolId,
        peer_index: PeerIndex,
        data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        self.send_message(proto_id, peer_index, data)
    }
    async fn async_quick_send_message_to(
        &self,
        peer_index: PeerIndex,
        data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        self.send_message_to(peer_index, data)
    }
    async fn async_quick_filter_broadcast(
        &self,
        target: TargetSession,
        data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        self.filter_broadcast(target, data)
    }
    async fn async_send_message(
        &self,
        _proto_id: ProtocolId,
        _peer_index: PeerIndex,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    async fn async_send_message_to(
        &self,
        _peer_index: PeerIndex,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    async fn async_filter_broadcast(
        &self,
        _target: TargetSession,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    async fn async_filter_broadcast_with_proto(
        &self,
        _proto_id: ProtocolId,
        _target: TargetSession,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    async fn async_quick_filter_broadcast_with_proto(
        &self,
        _proto_id: ProtocolId,
        _target: TargetSession,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    async fn async_disconnect(
        &self,
        peer_index: PeerIndex,
        _msg: &str,
    ) -> Result<(), kryvon_network::Error> {
        self.disconnected.lock().insert(peer_index);
        Ok(())
    }

    fn future_task(
        &self,
        _task: Pin<Box<dyn Future<Output = ()> + 'static + Send>>,
        _blocking: bool,
    ) -> Result<(), kryvon_network::Error> {
        //            task.await.expect("resolve future task error");
        Ok(())
    }

    fn quick_send_message(
        &self,
        proto_id: ProtocolId,
        peer_index: PeerIndex,
        data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        self.send_message(proto_id, peer_index, data)
    }
    fn quick_send_message_to(
        &self,
        peer_index: PeerIndex,
        data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        self.send_message_to(peer_index, data)
    }
    fn quick_filter_broadcast(
        &self,
        target: TargetSession,
        data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        self.filter_broadcast(target, data)
    }
    fn send_message(
        &self,
        _proto_id: ProtocolId,
        _peer_index: PeerIndex,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    fn send_message_to(
        &self,
        _peer_index: PeerIndex,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    fn filter_broadcast(
        &self,
        _target: TargetSession,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    fn quick_filter_broadcast_with_proto(
        &self,
        _proto_id: ProtocolId,
        _target: TargetSession,
        _data: Bytes,
    ) -> Result<(), kryvon_network::Error> {
        Ok(())
    }
    fn disconnect(&self, peer_index: PeerIndex, _msg: &str) -> Result<(), kryvon_network::Error> {
        self.disconnected.lock().insert(peer_index);
        Ok(())
    }
    // Interact with NetworkState
    fn get_peer(&self, peer_index: PeerIndex) -> Option<Peer> {
        self.peers.get(&peer_index).cloned()
    }
    fn with_peer_mut(&self, _peer_index: PeerIndex, _f: Box<dyn FnOnce(&mut Peer)>) {}
    fn connected_peers(&self) -> Vec<PeerIndex> {
        unimplemented!();
    }
    fn full_relay_connected_peers(&self) -> Vec<PeerIndex> {
        unimplemented!();
    }
    fn report_peer(&self, _peer_index: PeerIndex, _behaviour: Behaviour) {}
    fn ban_peer(&self, _peer_index: PeerIndex, _duration: Duration, _reason: String) {}
    // Other methods
    fn protocol_id(&self) -> ProtocolId {
        ProtocolId::new(1)
    }
}

fn mock_network_context(peer_num: usize) -> DummyNetworkContext {
    let mut peers = HashMap::default();
    for peer in 0..peer_num {
        peers.insert(peer.into(), mock_peer_info());
    }
    DummyNetworkContext {
        peers,
        disconnected: Arc::new(Mutex::new(HashSet::default())),
    }
}

include!("functions/state.rs");
