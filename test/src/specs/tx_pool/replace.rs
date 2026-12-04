mod conflict_relay;
pub use conflict_relay::{RbfCyclingAttack, SendConflictTxToRelay, SendConflictTxToRelayRBF};

use crate::{
    Node, Spec,
    rpc::RpcClient,
    util::{
        cell::gen_spendable,
        transaction::{always_success_transactions, get_tx_pool_conflicts, payment_chain},
    },
    utils::{assert_send_transaction_fail, wait_until},
};
use kryvon_jsonrpc_types::Status;
use kryvon_logger::info;
use kryvon_types::{
    core::{Capacity, FeeRate, TransactionView, capacity_bytes},
    packed::{Byte32, CellDep, CellDepBuilder, CellInput, CellOutputBuilder, OutPoint},
    prelude::*,
};

pub struct RbfEnable;
impl Spec for RbfEnable {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        node0.new_block_with_blocking(|template| template.number.value() != 13);
        let tx_hash_0 = node0.generate_transaction();
        let tx1 = node0.new_transaction(tx_hash_0);

        let output = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        let tx1 = tx1.as_advanced_builder().set_outputs(vec![output]).build();
        let tx1 = node0.sign_payment(tx1);

        node0.rpc_client().send_transaction(tx1.data().into());
        let ret = node0
            .rpc_client()
            .get_transaction_with_verbosity(tx1.hash(), 2);

        assert_eq!(ret.min_replace_fee, None);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(100);
        config.tx_pool.min_fee_rate = kryvon_types::core::FeeRate(100);
    }
}

pub struct RbfBasic;
impl Spec for RbfBasic {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        node0.new_block_with_blocking(|template| template.number.value() != 13);
        let tx_hash_0 = node0.generate_transaction();
        info!("Generate 2 txs with same input");
        let tx1 = node0.new_transaction(tx_hash_0.clone());
        let tx2_temp = node0.new_transaction(tx_hash_0);
        let output = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(99))
            .build();

        let tx1 = tx1.as_advanced_builder().set_outputs(vec![output]).build();
        let tx1 = node0.sign_payment(tx1);
        // assume tx1's replace fee is ok
        node0.rpc_client().send_transaction(tx1.data().into());
        let ret = node0
            .rpc_client()
            .get_transaction_with_verbosity(tx1.hash(), 2);
        let increment = FeeRate(1500)
            .fee(tx1.data().serialized_size_in_block() as u64)
            .as_u64();
        assert_eq!(ret.fee.unwrap().value(), capacity_bytes!(1).as_u64());
        assert_eq!(
            ret.min_replace_fee.unwrap().value(),
            capacity_bytes!(1).as_u64() + increment
        );

        // Set tx2 fee to a higher value, tx1 capacity is 99, set tx2 capacity to 95 for +4 fee.
        let output = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(95))
            .build();

        let tx2 = tx2_temp
            .as_advanced_builder()
            .set_outputs(vec![output])
            .build();
        let tx2 = node0.sign_payment(tx2);

        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_ok(), "tx2 should replace with old tx");
        assert_eq!(get_tx_pool_conflicts(node0), vec![tx1.hash().into()]);

        let ret = node0
            .rpc_client()
            .get_transaction_with_verbosity(tx2.hash(), 2);
        assert_eq!(ret.fee.unwrap().value(), capacity_bytes!(5).as_u64());
        assert_eq!(
            ret.min_replace_fee.unwrap().value(),
            capacity_bytes!(5).as_u64() + increment
        );

        node0.mine_with_blocking(|template| template.proposals.len() != 2);
        node0.mine_with_blocking(|template| template.number.value() != 14);
        node0.mine_with_blocking(|template| template.transactions.len() != 2);

        let tip_block = node0.get_tip_block();
        let commit_txs_hash: Vec<_> = tip_block
            .transactions()
            .iter()
            .map(TransactionView::hash)
            .collect();

        // RBF (Replace-By-Fees) is enabled
        assert!(!commit_txs_hash.contains(&tx1.hash()));
        assert!(commit_txs_hash.contains(&tx2.hash()));

        // when tx2 should be committed
        let ret = node0.rpc_client().get_transaction(tx2.hash());
        assert!(
            matches!(ret.tx_status.status, Status::Committed),
            "tx2 should be committed"
        );

        // verbosity = 1
        let ret = node0
            .rpc_client()
            .get_transaction_with_verbosity(tx1.hash(), 1);
        assert!(ret.transaction.is_none());
        assert!(matches!(ret.tx_status.status, Status::Rejected));
        assert!(ret.tx_status.reason.unwrap().contains("RBFRejected"));

        // verbosity = 2
        let ret = node0
            .rpc_client()
            .get_transaction_with_verbosity(tx2.hash(), 2);
        assert!(ret.transaction.is_some());
        assert!(matches!(ret.tx_status.status, Status::Committed));

        let ret = node0
            .rpc_client()
            .get_transaction_with_verbosity(tx1.hash(), 2);
        assert!(ret.transaction.is_none());
        assert!(matches!(ret.tx_status.status, Status::Rejected));
        assert!(ret.tx_status.reason.unwrap().contains("RBFRejected"));
        assert_eq!(get_tx_pool_conflicts(node0), vec![tx1.hash().into()]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_fee_rate = kryvon_types::core::FeeRate(1000);
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfSameInput;
impl Spec for RbfSameInput {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        node0.new_block_with_blocking(|template| template.number.value() != 13);
        let tx_hash_0 = node0.generate_transaction();
        info!("Generate 2 txs with same input");
        let tx1 = node0.new_transaction(tx_hash_0.clone());
        let tx2_temp = node0.new_transaction(tx_hash_0);

        let tx2 = tx2_temp.as_advanced_builder().build();

        node0.rpc_client().send_transaction(tx1.data().into());
        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
        let message = res.err().unwrap().to_string();
        assert!(message.contains("PoolRejectedDuplicatedTransaction"));
        assert_eq!(get_tx_pool_conflicts(node0), vec![]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfOnlyForResolveDead;
impl Spec for RbfOnlyForResolveDead {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        node0.new_block_with_blocking(|template| template.number.value() != 13);

        let tx_hash_0 = node0.generate_transaction();

        let tx1 = node0.new_transaction(tx_hash_0);

        // This is an unknown input
        let tx_hash_1 = Byte32::zero();
        let tx2 = tx1
            .as_advanced_builder()
            .set_inputs(vec![{
                CellInput::new_builder()
                    .previous_output(OutPoint::new(tx_hash_1, 0))
                    .build()
            }])
            .build();

        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        let message = res.err().unwrap().to_string();
        assert!(message.contains("TransactionFailedToResolve: Resolve failed Unknown"));
        assert_eq!(get_tx_pool_conflicts(node0), vec![]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfSameInputwithLessFee;

// RBF Rule #3, #4
impl Spec for RbfSameInputwithLessFee {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        node0.new_block_with_blocking(|template| template.number.value() != 13);
        let tx_hash_0 = node0.generate_transaction();
        info!("Generate 2 txs with same input");
        let tx1 = node0.new_transaction(tx_hash_0.clone());
        let tx2_temp = node0.new_transaction(tx_hash_0);

        let output1 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        let tx1 = tx1.as_advanced_builder().set_outputs(vec![output1]).build();
        let tx1 = node0.sign_payment(tx1);

        // Set tx2 fee to a lower value
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(90))
            .build();

        let tx2 = tx2_temp
            .as_advanced_builder()
            .set_outputs(vec![output2])
            .build();
        let tx2 = node0.sign_payment(tx2);

        node0.rpc_client().send_transaction(tx1.data().into());
        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
        let message = res.err().unwrap().to_string();
        let actual = capacity_bytes!(10).as_u64();
        let required = capacity_bytes!(20).as_u64()
            + FeeRate(1500)
                .fee(tx2.data().serialized_size_in_block() as u64)
                .as_u64();
        assert!(
            message.contains(&format!(
                "Tx's current fee is {actual}, expect it to >= {required} to replace old txs"
            )),
            "{message}"
        );

        // local submit tx RBF check failed, will be added into conflicts pool
        assert_eq!(get_tx_pool_conflicts(node0), vec![tx2.hash().into()]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfTooManyDescendants;

// RBF Rule #5
impl Spec for RbfTooManyDescendants {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();

        // build txs chain
        let tx0 = node0.new_transaction_spend_tip_cellbase();
        let tx0_temp = tx0.clone();
        let max_count = 101;
        let txs = payment_chain(node0, tx0, max_count + 1);
        assert_eq!(txs.len(), max_count + 1);
        // send tx chain
        for tx in txs[..=max_count - 1].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }

        // Set tx2 fee to a higher value
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        let tx2 = tx0_temp
            .as_advanced_builder()
            .set_outputs(vec![output2])
            .build();
        let tx2 = node0.sign_payment(tx2);

        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
        assert!(
            res.err()
                .unwrap()
                .to_string()
                .contains("Tx conflict with too many txs")
        );

        // local submit tx RBF check failed, will not in conflicts pool
        assert_eq!(get_tx_pool_conflicts(node0), vec![tx2.hash().into()]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = FeeRate(1500);
        config.tx_pool.max_ancestors_count = 102;
    }
}

pub struct RbfContainNewTx;

// RBF Rule #2
impl Spec for RbfContainNewTx {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();

        // build txs chain
        let tx0 = node0.new_transaction_spend_tip_cellbase();
        let max_count = 5;
        let txs = payment_chain(node0, tx0, max_count + 1);
        assert_eq!(txs.len(), max_count + 1);
        // send tx chain
        for tx in txs[..=max_count - 1].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }

        let clone_tx = txs[2].clone();
        // Set tx2 fee to a higher value
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        let tx2 = clone_tx
            .as_advanced_builder()
            .set_inputs(vec![
                {
                    CellInput::new_builder()
                        .previous_output(OutPoint::new(txs[1].hash(), 0))
                        .build()
                },
                {
                    CellInput::new_builder()
                        .previous_output(OutPoint::new(txs[4].hash(), 0))
                        .build()
                },
            ])
            .set_outputs(vec![output2])
            .build();
        let tx2 = node0.sign_payment(tx2);

        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
        assert!(
            res.err()
                .unwrap()
                .to_string()
                .contains("new Tx contains unconfirmed inputs")
        );

        // local submit tx RBF check failed, will be in conflicts pool
        assert_eq!(get_tx_pool_conflicts(node0), vec![tx2.hash().into()]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfContainInvalidInput;

// RBF Rule #2
impl Spec for RbfContainInvalidInput {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();

        // build txs chain
        let tx0 = node0.new_transaction_spend_tip_cellbase();
        let max_count = 5;
        let txs = payment_chain(node0, tx0, max_count + 1);
        assert_eq!(txs.len(), max_count + 1);
        // send Tx chain
        for tx in txs[..=max_count - 1].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }

        let clone_tx = txs[2].clone();
        // Set tx2 fee to a higher value
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        let tx2 = clone_tx
            .as_advanced_builder()
            .set_inputs(vec![
                {
                    CellInput::new_builder()
                        .previous_output(OutPoint::new(txs[1].hash(), 0))
                        .build()
                },
                {
                    CellInput::new_builder()
                        .previous_output(OutPoint::new(txs[3].hash(), 0))
                        .build()
                },
            ])
            .set_outputs(vec![output2])
            .build();
        let tx2 = node0.sign_payment(tx2);

        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
        assert!(
            res.err()
                .unwrap()
                .to_string()
                .contains("new Tx contains inputs in descendants of to be replaced Tx")
        );

        // local submit tx RBF check failed, will not in conflicts pool
        assert_eq!(get_tx_pool_conflicts(node0), vec![tx2.hash().into()]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfChildPayForParent;

// RBF Rule #2
impl Spec for RbfChildPayForParent {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();

        // build txs chain
        let tx0 = node0.new_transaction_spend_tip_cellbase();
        let mut txs = vec![tx0];
        let max_count = 5;

        let output5 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        while txs.len() <= max_count {
            let parent = txs.last().unwrap();
            // we set tx5's fee to higher, so tx5 will pay for tx1
            let output = if txs.len() == max_count - 1 {
                output5.clone()
            } else {
                parent.output(0).unwrap()
            };
            let child = parent
                .as_advanced_builder()
                .set_inputs(vec![{
                    CellInput::new_builder()
                        .previous_output(OutPoint::new(parent.hash(), 0))
                        .build()
                }])
                .set_outputs(vec![output])
                .build();
            txs.push(node0.sign_payment_from_parents(child, &[parent]));
        }
        assert_eq!(txs.len(), max_count + 1);
        // send Tx chain
        for tx in txs[..=max_count - 1].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }

        let clone_tx = txs[2].clone();
        // Set tx2 fee to a higher value, but not enough to pay for tx4
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(90))
            .build();

        let new_tx = clone_tx
            .as_advanced_builder()
            .set_inputs(vec![{
                CellInput::new_builder()
                    .previous_output(OutPoint::new(txs[1].hash(), 0))
                    .build()
            }])
            .set_outputs(vec![output2])
            .build();
        let new_tx = node0.sign_payment(new_tx);

        let res = node0
            .rpc_client()
            .send_transaction_result(new_tx.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
        let actual = capacity_bytes!(10).as_u64();
        let required = capacity_bytes!(20).as_u64()
            + FeeRate(1500)
                .fee(new_tx.data().serialized_size_in_block() as u64)
                .as_u64();
        let message = res.unwrap_err().to_string();
        assert!(message.contains(&format!(
            "RBF rejected: Tx's current fee is {actual}, expect it to >= {required} to replace old txs"
        )), "{message}");

        // local submit tx RBF check failed, will be in conflicts pool
        assert_eq!(get_tx_pool_conflicts(node0), vec![new_tx.hash().into()]);

        // let's try a new transaction with new higher fee
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(75))
            .build();
        let new_tx_ok = clone_tx
            .as_advanced_builder()
            .set_inputs(vec![{
                CellInput::new_builder()
                    .previous_output(OutPoint::new(txs[1].hash(), 0))
                    .build()
            }])
            .set_outputs(vec![output2])
            .build();
        let new_tx_ok = node0.sign_payment(new_tx_ok);
        let res = node0
            .rpc_client()
            .send_transaction_result(new_tx_ok.data().into());
        assert!(res.is_ok(), "{res:?}");

        // replaced txs are in conflicts pool
        // tx2 tx3 tx4 is replaced
        let mut expected: Vec<kryvon_types::H256> = txs[2..=max_count - 1]
            .iter()
            .map(|tx| tx.hash().into())
            .collect::<Vec<_>>();
        expected.push(new_tx.hash().into());
        expected.sort_unstable();
        let conflicts = get_tx_pool_conflicts(node0);
        assert_eq!(conflicts, expected);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfContainInvalidCells;

// RBF Rule, contains cell from conflicts txs
impl Spec for RbfContainInvalidCells {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();

        let cells = gen_spendable(node0, 3);
        let txs = always_success_transactions(node0, &cells);
        for tx in txs.iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }

        let clone_tx = txs[2].clone();

        let cell = CellDep::new_builder()
            .out_point(OutPoint::new(txs[1].hash(), 0))
            .build();

        // Set tx2 fee to a higher value
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();
        let tx2 = clone_tx
            .as_advanced_builder()
            .set_inputs(vec![{
                CellInput::new_builder()
                    .previous_output(OutPoint::new(txs[1].hash(), 0))
                    .build()
            }])
            .set_cell_deps(vec![cell])
            .set_outputs(vec![output2])
            .build();
        let tx2 = node0.sign_payment(tx2);

        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
        // script verification failed because of invalid cell dep, will not in conflicts pool
        assert_eq!(get_tx_pool_conflicts(node0), vec![]);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfRejectReplaceProposed;

// RBF Rule #6
// We removed rule #6, even tx in `Gap` and `Proposed` status can be replaced.
impl Spec for RbfRejectReplaceProposed {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();

        // build txs chain
        let tx0 = node0.new_transaction_spend_tip_cellbase();
        let max_count = 5;
        let txs = payment_chain(node0, tx0, max_count + 1);
        assert_eq!(txs.len(), max_count + 1);
        // send Tx chain
        for tx in txs[..=max_count - 1].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }

        let proposed = node0.mine_with_blocking(|template| template.proposals.len() != max_count);
        let ret = node0.rpc_client().get_transaction(txs[2].hash());
        assert!(
            matches!(ret.tx_status.status, Status::Pending),
            "tx1 should be pending"
        );

        node0.mine_with_blocking(|template| template.number.value() != (proposed + 1));

        let rpc_client0 = node0.rpc_client();
        let ret = wait_until(20, || {
            let res = rpc_client0.get_transaction(txs[2].hash());
            res.tx_status.status == Status::Proposed
        });
        assert!(ret, "tx1 should be proposed");

        let clone_tx = txs[2].clone();
        // Set tx2 fee to a higher value
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        let tx1_hash = txs[2].hash();
        let tx2 = clone_tx
            .as_advanced_builder()
            .set_outputs(vec![output2])
            .build();
        let tx2 = node0.sign_payment(tx2);

        // begin to RBF
        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_ok(), "{res:?}");

        let old_tx_status = node0.rpc_client().get_transaction(tx1_hash).tx_status;
        assert_eq!(old_tx_status.status, Status::Rejected);
        assert!(old_tx_status.reason.unwrap().contains("RBFRejected"));

        let tx2_status = node0.rpc_client().get_transaction(tx2.hash()).tx_status;
        assert_eq!(tx2_status.status, Status::Pending);

        let window_count = node0.consensus().tx_proposal_window().closest();
        node0.mine(window_count);
        // since old tx is already in BlockAssembler,
        // tx1 will be committed, even it is not in tx_pool and with `Rejected` status now
        let ret = wait_until(20, || {
            let res = rpc_client0.get_transaction(txs[2].hash());
            res.tx_status.status == Status::Committed
        });
        assert!(ret, "tx1 should be committed");
        let tx1_status = node0.rpc_client().get_transaction(txs[2].hash()).tx_status;
        assert_eq!(tx1_status.status, Status::Committed);

        // tx2 will be marked as `Rejected` because callback of `remove_committed_txs` from tx1
        let tx2_status = node0.rpc_client().get_transaction(tx2.hash()).tx_status;
        assert_eq!(tx2_status.status, Status::Rejected);

        // the same tx2 can not be sent again
        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");

        // resolve tx2 failed with `unknown` when resolve inputs used by tx1
        assert!(
            res.err()
                .unwrap()
                .to_string()
                .contains("TransactionFailedToResolve: Resolve failed Unknown")
        );
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfReplaceProposedSuccess;

// RBF Rule #6
// We removed rule #6, this spec testing that we can replace tx in `Gap` and `Proposed` successfully.
impl Spec for RbfReplaceProposedSuccess {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();

        // build txs chain
        let tx0 = node0.new_transaction_spend_tip_cellbase();
        let max_count = 5;
        let txs = payment_chain(node0, tx0, max_count + 1);
        assert_eq!(txs.len(), max_count + 1);
        // send Tx chain
        for tx in txs[..=max_count - 1].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }

        let proposed = node0.mine_with_blocking(|template| template.proposals.len() != max_count);
        let ret = node0.rpc_client().get_transaction(txs[2].hash());
        assert!(
            matches!(ret.tx_status.status, Status::Pending),
            "tx1 should be pending"
        );

        node0.mine_with_blocking(|template| template.number.value() != (proposed + 1));

        let rpc_client0 = node0.rpc_client();
        let ret = wait_until(20, || {
            let res = rpc_client0.get_transaction(txs[2].hash());
            res.tx_status.status == Status::Proposed
        });
        assert!(ret, "tx1 should be proposed");

        let clone_tx = txs[2].clone();
        // Set tx2 fee to a higher value
        let output2 = CellOutputBuilder::default()
            .lock(node0.always_success_script())
            .capacity(capacity_bytes!(80))
            .build();

        let tx1_hash = txs[2].hash();
        let tx2 = clone_tx
            .as_advanced_builder()
            .set_outputs(vec![output2])
            .build();
        let tx2 = node0.sign_payment(tx2);

        // begin to RBF
        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_ok(), "{res:?}");

        let old_tx_status = node0.rpc_client().get_transaction(tx1_hash).tx_status;
        assert_eq!(old_tx_status.status, Status::Rejected);
        assert!(old_tx_status.reason.unwrap().contains("RBFRejected"));

        let tx2_status = node0.rpc_client().get_transaction(tx2.hash()).tx_status;
        assert_eq!(tx2_status.status, Status::Pending);

        // submit a blank block
        let example = node0.new_block(None, None, None);
        let blank_block = example
            .as_advanced_builder()
            .set_proposals(vec![])
            .set_transactions(vec![example.transaction(0).unwrap()])
            .build();
        node0.submit_block(&blank_block);

        wait_until(10, move || node0.get_tip_block() == blank_block);

        let window_count = node0.consensus().tx_proposal_window().closest();
        node0.mine(window_count);

        let ret = wait_until(20, || {
            let res = rpc_client0.get_transaction(tx2.hash());
            res.tx_status.status == Status::Proposed
        });
        assert!(ret, "tx2 should be proposed");
        let tx1_status = node0.rpc_client().get_transaction(txs[2].hash()).tx_status;
        assert_eq!(tx1_status.status, Status::Rejected);

        let mut expected = [
            txs[2].hash().into(),
            txs[3].hash().into(),
            txs[4].hash().into(),
        ];
        expected.sort_unstable();
        assert_eq!(get_tx_pool_conflicts(node0), expected);

        let window_count = node0.consensus().tx_proposal_window().closest();
        node0.mine(window_count);
        // since old tx is already in BlockAssembler,
        // tx1 will be committed, even it is not in tx_pool and with `Rejected` status now
        let ret = wait_until(20, || {
            let res = rpc_client0.get_transaction(tx2.hash());
            res.tx_status.status == Status::Committed
        });
        assert!(ret, "tx2 should be committed");

        // the same tx2 can not be sent again
        let res = node0
            .rpc_client()
            .send_transaction_result(tx2.data().into());
        assert!(res.is_err(), "tx2 should be rejected");
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfConcurrency;
impl Spec for RbfConcurrency {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        node0.new_block_with_blocking(|template| template.number.value() != 13);
        let tx_hash_0 = node0.generate_transaction();
        info!("Generate 4 txs with same input");
        let tx1 = node0.new_transaction(tx_hash_0.clone());

        let mut conflicts = vec![tx1];
        // tx1 capacity is 100, set other txs to higher fee
        let fees = [
            capacity_bytes!(83),
            capacity_bytes!(82),
            capacity_bytes!(81),
            capacity_bytes!(80),
        ];
        for fee in fees.iter() {
            let tx2_temp = node0.new_transaction(tx_hash_0.clone());
            let output = CellOutputBuilder::default()
                .lock(node0.always_success_script())
                .capacity(fee)
                .build();

            let tx2 = tx2_temp
                .as_advanced_builder()
                .set_outputs(vec![output])
                .build();
            let tx2 = node0.sign_payment(tx2);
            conflicts.push(tx2);
        }

        // make 5 threads to set_transaction concurrently
        let mut handles = vec![];
        for tx in &conflicts {
            let cur_tx = tx.clone();
            let rpc_address = node0.rpc_listen();
            let handle = std::thread::spawn(move || {
                let rpc_client = RpcClient::new(&rpc_address);
                let _ = rpc_client.send_transaction_result(cur_tx.data().into());
            });
            handles.push(handle);
        }
        for handle in handles {
            let _ = handle.join();
        }

        let status: Vec<_> = conflicts
            .iter()
            .map(|tx| {
                let res = node0.rpc_client().get_transaction(tx.hash());
                res.tx_status.status
            })
            .collect();

        // the last tx should be in Pending(with the highest fee), others should be in Rejected
        assert_eq!(status[4], Status::Pending);
        for s in status.iter().take(4) {
            assert_eq!(*s, Status::Rejected);
        }

        let mut expected: Vec<kryvon_types::H256> =
            conflicts.iter().take(4).map(|x| x.hash().into()).collect();
        expected.sort_unstable();
        assert_eq!(get_tx_pool_conflicts(node0), expected);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = kryvon_types::core::FeeRate(1500);
    }
}

pub struct RbfCellDepsCheck;
impl Spec for RbfCellDepsCheck {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node = &nodes[0];
        node.mine_until_out_bootstrap_period();

        let original = node.new_transaction_spend_tip_cellbase();
        node.submit_transaction(&original);
        let input = original.inputs().get(0).unwrap().previous_output();
        let replacement =
            node.new_transaction_with_since_capacity(input.tx_hash(), 0, capacity_bytes!(80));

        let unsupported = replacement
            .as_advanced_builder()
            .cell_dep(CellDepBuilder::default().out_point(input).build())
            .build();
        assert_send_transaction_fail(node, &unsupported, "Malformed payment transaction");
        assert_eq!(
            node.get_transaction(original.hash()).status,
            Status::Pending
        );
        assert!(get_tx_pool_conflicts(node).is_empty());

        node.submit_transaction(&replacement);
        assert_eq!(
            node.get_transaction(original.hash()).status,
            Status::Rejected
        );
        assert_eq!(
            node.get_transaction(replacement.hash()).status,
            Status::Pending
        );
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_rbf_rate = FeeRate(1500);
    }
}
