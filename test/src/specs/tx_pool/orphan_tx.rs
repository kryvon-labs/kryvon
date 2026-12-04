use crate::util::transaction::{relay_tx, send_tx};
use crate::utils::wait_until;
use crate::{Net, Node, Spec};
use kryvon_crypto::transaction::SQISIGN_VERIFY_CYCLES;
use kryvon_jsonrpc_types::{Status, TxPoolInfo};
use kryvon_network::SupportProtocols;
use kryvon_types::packed::CellOutputBuilder;
use kryvon_types::{
    bytes::Bytes,
    core::{Capacity, TransactionBuilder, TransactionView, capacity_bytes},
    packed,
};
use kryvon_types::{
    packed::{CellInput, OutPoint},
    prelude::*,
};

const TX_POOL_COUNT_TIMEOUT_SECS: u64 = 30;

fn connect_relay_peer(spec_name: &str, node: &Node) -> Net {
    let mut net = Net::new(
        spec_name,
        node.consensus(),
        vec![SupportProtocols::Sync, SupportProtocols::RelayV3],
    );
    net.connect(node);
    net
}

fn child_payment(
    node: &Node,
    parents: &[(&TransactionView, u32)],
    capacities: &[Capacity],
) -> TransactionView {
    let inputs = parents
        .iter()
        .map(|&(parent, index)| CellInput::new(OutPoint::new(parent.hash(), index), 0));
    let lock = node.always_success_script();
    let tx = TransactionBuilder::default()
        .inputs(inputs)
        .outputs(capacities.iter().map(|capacity| {
            CellOutputBuilder::default()
                .capacity(*capacity)
                .lock(lock.clone())
                .build()
        }))
        .set_outputs_data(vec![packed::Bytes::default(); capacities.len()])
        .build();
    node.sign_payment_from_parents(
        tx,
        &parents
            .iter()
            .map(|(parent, _)| *parent)
            .collect::<Vec<_>>(),
    )
}

pub struct OrphanTxAccepted;

impl Spec for OrphanTxAccepted {
    crate::setup!(num_nodes: 1);

    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &mut nodes[0];
        node0.mine_until_out_bootstrap_period();

        let net = connect_relay_peer(self.name(), node0);
        let parent_tx = node0.new_transaction_spend_tip_cellbase();
        let child_tx = child_payment(node0, &[(&parent_tx, 0)], &[capacity_bytes!(80)]);

        relay_tx(&net, node0, child_tx, SQISIGN_VERIFY_CYCLES);
        assert_tx_pool_counts(
            node0,
            1,
            0,
            "Send child tx first, it will be added to orphan tx pool",
        );

        relay_tx(&net, node0, parent_tx, SQISIGN_VERIFY_CYCLES);
        assert_tx_pool_counts(
            node0,
            0,
            2,
            "Send parent tx, the child tx will be moved from orphan tx pool to pending tx pool",
        );
    }
}

pub struct OrphanTxRejected;

impl Spec for OrphanTxRejected {
    crate::setup!(num_nodes: 1);

    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &mut nodes[0];
        node0.mine_until_out_bootstrap_period();

        let net = connect_relay_peer(self.name(), node0);
        let parent_tx = node0.new_transaction_spend_tip_cellbase();
        let child_tx = child_payment(node0, &[(&parent_tx, 0)], &[capacity_bytes!(80)])
            .as_advanced_builder()
            .set_witnesses(parent_tx.witnesses().into_iter().collect())
            .build();
        let child_hash = child_tx.hash();

        relay_tx(&net, node0, child_tx, SQISIGN_VERIFY_CYCLES);
        assert_tx_pool_counts(
            node0,
            1,
            0,
            "Send child tx first, it will be added to orphan tx pool",
        );

        relay_tx(&net, node0, parent_tx, SQISIGN_VERIFY_CYCLES);
        assert_tx_pool_counts(
            node0,
            0,
            1,
            "Send parent tx, the child tx will be removed from the orphan pool for an invalid signature",
        );
        wait_until(20, || node0.rpc_client().get_banned_addresses().len() == 1);

        let ret = node0
            .rpc_client()
            .get_transaction_with_verbosity(child_hash, 2);
        assert!(ret.transaction.is_none());
        assert!(matches!(ret.tx_status.status, Status::Rejected));
    }
}

// construct a tx chain with such structure:
//
//               parent
//                 |
//                tx1
//              /  |  \
//           tx11 tx12 tx13
//             \   |   /
//              final_tx
//
fn build_tx_chain(
    node0: &Node,
) -> (
    Net,
    (
        TransactionView,
        TransactionView,
        TransactionView,
        TransactionView,
        TransactionView,
        TransactionView,
    ),
) {
    node0.mine_until_out_bootstrap_period();
    let parent = node0.new_transaction_with_capacity(capacity_bytes!(800));

    let tx1 = child_payment(node0, &[(&parent, 0)], &[capacity_bytes!(200); 3]);
    let [tx11, tx12, tx13] =
        [0, 1, 2].map(|index| child_payment(node0, &[(&tx1, index)], &[capacity_bytes!(100)]));
    let final_tx = child_payment(
        node0,
        &[(&tx11, 0), (&tx12, 0), (&tx13, 0)],
        &[capacity_bytes!(80)],
    );
    let net = connect_relay_peer("orphan_tx_test", node0);

    (net, (parent, tx1, tx11, tx12, tx13, final_tx))
}

fn run_replay_tx(
    net: &Net,
    node0: &Node,
    tx: TransactionView,
    orphan_tx_cnt: u64,
    pending_cnt: u64,
) -> bool {
    let tx_hash = tx.hash();
    relay_tx(net, node0, tx, SQISIGN_VERIFY_CYCLES);

    assert_tx_pool_counts(
        node0,
        orphan_tx_cnt,
        pending_cnt,
        &format!("after relaying tx {tx_hash}"),
    );
    true
}

fn run_send_tx(
    net: &Net,
    node0: &Node,
    tx: TransactionView,
    orphan_tx_cnt: u64,
    pending_cnt: u64,
) -> bool {
    let tx_hash = tx.hash();
    send_tx(net, node0, tx, SQISIGN_VERIFY_CYCLES);

    assert_tx_pool_counts(
        node0,
        orphan_tx_cnt,
        pending_cnt,
        &format!("after sending tx {tx_hash}"),
    );
    true
}

fn assert_tx_pool_counts(node0: &Node, orphan_tx_cnt: u64, pending_cnt: u64, assert_message: &str) {
    let mut last = TxPoolInfo::default();
    let result = wait_until(TX_POOL_COUNT_TIMEOUT_SECS, || {
        last = node0.get_tip_tx_pool_info();
        last.orphan.value() == orphan_tx_cnt && last.pending.value() == pending_cnt
    });
    assert!(
        result,
        "{}: expected orphan={}, pending={} within {}s, got orphan={}, pending={}, proposed={}, verify_queue_size={}",
        assert_message,
        orphan_tx_cnt,
        pending_cnt,
        TX_POOL_COUNT_TIMEOUT_SECS,
        last.orphan.value(),
        last.pending.value(),
        last.proposed.value(),
        last.verify_queue_size.value(),
    );
}

fn should_receive_get_relay_transactions(net: &Net, node0: &Node, assert_message: &str) {
    let ret = net.should_receive(node0, |data: &Bytes| {
        packed::RelayMessage::from_slice(data)
            .map(|message| message.to_enum().item_name() == packed::GetRelayTransactions::NAME)
            .unwrap_or(false)
    });
    assert!(ret, "{}", assert_message);
}

pub struct TxPoolOrphanNormal;
impl Spec for TxPoolOrphanNormal {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let (net, (parent, tx1, tx11, tx12, tx13, final_tx)) = build_tx_chain(node0);

        assert!(
            run_replay_tx(&net, node0, parent, 0, 1),
            "parent sended expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, tx1, 0, 2),
            "tx1 is sent expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, tx11, 0, 3),
            "tx11 is sent expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, tx12, 0, 4),
            "tx12 is sent expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, tx13, 0, 5),
            "tx13 is sent expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, final_tx, 0, 6),
            "final_tx is sent expect nothing in orphan pool"
        );
    }
}

pub struct TxPoolOrphanReverse;
impl Spec for TxPoolOrphanReverse {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let (net, (parent, tx1, tx11, tx12, tx13, final_tx)) = build_tx_chain(node0);

        assert!(
            run_replay_tx(&net, node0, final_tx, 1, 0),
            "expect final_tx is in orphan pool"
        );
        should_receive_get_relay_transactions(&net, node0, "node should ask for tx11 tx12 tx13");

        assert!(run_send_tx(&net, node0, tx13, 2, 0), "tx13 in orphan pool");
        should_receive_get_relay_transactions(&net, node0, "node should ask for tx1");

        assert!(
            run_send_tx(&net, node0, tx12, 3, 0),
            "tx12 is in orphan pool"
        );
        assert!(run_send_tx(&net, node0, tx11, 4, 0), "tx11 is in orphan");
        assert!(run_send_tx(&net, node0, tx1, 5, 0), "tx1 is in orphan");

        should_receive_get_relay_transactions(&net, node0, "node should ask for parent");
        assert!(run_send_tx(&net, node0, parent, 0, 6), "all is in pending");
    }
}

pub struct TxPoolOrphanUnordered;
impl Spec for TxPoolOrphanUnordered {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let (net, (parent, tx1, tx11, tx12, tx13, final_tx)) = build_tx_chain(node0);

        assert!(
            run_replay_tx(&net, node0, final_tx, 1, 0),
            "expect final_tx is in orphan pool"
        );

        should_receive_get_relay_transactions(&net, node0, "node should ask for tx11 tx12 tx13");

        assert!(run_send_tx(&net, node0, tx11, 2, 0), "tx11 in orphan pool");
        should_receive_get_relay_transactions(&net, node0, "node should ask for tx1");

        let tx12_clone = tx12.clone();
        assert!(
            run_send_tx(&net, node0, tx12, 3, 0),
            "tx12 is in orphan pool"
        );

        // set tx12_clone with rpc
        let ret = node0
            .rpc_client()
            .send_transaction_result(tx12_clone.data().into());
        assert!(
            ret.err()
                .unwrap()
                .to_string()
                .contains("already exists in transaction_pool")
        );

        assert!(
            run_replay_tx(&net, node0, parent, 3, 1),
            "parent is sent, should be in pending without change orphan pool"
        );
        assert!(
            run_send_tx(&net, node0, tx1, 1, 4),
            "tx1 is sent, orphan pool only contains final_tx"
        );

        assert!(
            run_send_tx(&net, node0, tx13, 0, 6),
            "tx13 is sent, orphan pool is empty"
        );
    }
}

pub struct TxPoolOrphanPartialInputUnknown;
impl Spec for TxPoolOrphanPartialInputUnknown {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let (net, (parent, tx1, tx11, tx12, tx13, final_tx)) = build_tx_chain(node0);

        assert!(
            run_replay_tx(&net, node0, parent, 0, 1),
            "parent sended expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, tx1, 0, 2),
            "tx1 is sent expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, tx11, 0, 3),
            "tx11 is sent expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, tx12, 0, 4),
            "tx12 is sent expect nothing in orphan pool"
        );
        assert!(
            run_replay_tx(&net, node0, final_tx, 1, 4),
            "expect final_tx is in orphan pool"
        );

        should_receive_get_relay_transactions(&net, node0, "node should ask for tx13");
        assert!(
            run_send_tx(&net, node0, tx13, 0, 6),
            "tx13 is sent, orphan pool is empty"
        );
    }
}

pub struct TxPoolOrphanDoubleSpend;
impl Spec for TxPoolOrphanDoubleSpend {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        node0.mine_until_out_bootstrap_period();
        let parent = node0.new_transaction_with_capacity(capacity_bytes!(800));

        let tx1 = child_payment(node0, &[(&parent, 0)], &[capacity_bytes!(200); 3]);
        let tx11 = child_payment(node0, &[(&tx1, 0)], &[capacity_bytes!(100)]);
        let tx12 = child_payment(node0, &[(&tx1, 0)], &[capacity_bytes!(120)]);
        let net = connect_relay_peer(self.name(), node0);

        assert!(
            run_replay_tx(&net, node0, tx11, 1, 0),
            "tx11 in orphan pool"
        );

        assert!(
            run_replay_tx(&net, node0, tx12, 2, 0),
            "tx12 in orphan pool"
        );
    }
}
