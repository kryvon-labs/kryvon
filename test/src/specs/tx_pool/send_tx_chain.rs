use crate::specs::tx_pool::utils::prepare_tx_family;
use crate::util::transaction::payment_chain;
use crate::utils::blank;
use crate::utils::propose;
use crate::{Node, Spec};
use kryvon_jsonrpc_types::TxStatus;
use kryvon_logger::info;
use kryvon_types::core::FeeRate;

pub struct SendTxChain;

const MAX_ANCESTORS_COUNT: usize = 1000;

impl Spec for SendTxChain {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        // build txs chain
        let txs = payment_chain(
            node0,
            node0.new_transaction_spend_tip_cellbase(),
            MAX_ANCESTORS_COUNT + 1,
        );
        assert_eq!(txs.len(), MAX_ANCESTORS_COUNT + 1);
        // send tx chain
        info!("submit fresh txs chain to node0");
        for tx in txs[..=MAX_ANCESTORS_COUNT - 1].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }
        // The last one will be rejected
        let ret = node0
            .rpc_client()
            .send_transaction_result(txs[MAX_ANCESTORS_COUNT].data().into());
        assert!(ret.is_err());

        node0.mine(3);

        // build txs chain
        let txs = payment_chain(
            node0,
            node0.new_transaction_spend_tip_cellbase(),
            MAX_ANCESTORS_COUNT + 1,
        );
        assert_eq!(txs.len(), MAX_ANCESTORS_COUNT + 1);

        let proposals = txs.iter().collect::<Vec<_>>();
        node0.submit_block(&propose(node0, &proposals));
        node0.mine(node0.consensus().tx_proposal_window().closest());

        info!("submit proposed txs chain to node0");
        // send tx chain
        for tx in txs[..MAX_ANCESTORS_COUNT].iter() {
            let ret = node0.rpc_client().send_transaction_result(tx.data().into());
            assert!(ret.is_ok(), "{ret:?}");
        }
        let ret = node0
            .rpc_client()
            .send_transaction_result(txs.last().unwrap().data().into());
        assert!(ret.is_err());
        assert!(
            ret.err()
                .unwrap()
                .to_string()
                .contains("Transaction exceeded maximum ancestors count limit")
        );
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_fee_rate = FeeRate::from_u64(0);
        config.tx_pool.max_ancestors_count = MAX_ANCESTORS_COUNT;
    }
}

pub struct SendTxChainRevOrder;

impl Spec for SendTxChainRevOrder {
    crate::setup!(num_nodes: 1);

    // Case: Check txpool will evict tx when tx check failed during block_assembler
    //       avoid to stay for a long time in the pool
    fn run(&self, nodes: &mut Vec<Node>) {
        let node_a = &nodes[0];
        let window = node_a.consensus().tx_proposal_window();

        node_a.mine_until_out_bootstrap_period();
        let family = prepare_tx_family(node_a);

        node_a.submit_transaction(family.a());
        node_a.submit_transaction(family.b());

        let tx_pool_info = node_a.rpc_client().tx_pool_info();
        assert_eq!(tx_pool_info.pending.value(), 2);

        // send the child tx firstly
        node_a.submit_block(&propose(node_a, &[family.b()]));

        assert!(node_a.get_transaction(family.a().hash()) == TxStatus::pending());
        assert!(node_a.get_transaction(family.b().hash()) == TxStatus::pending());
        (0..window.closest()).for_each(|_| {
            node_a.submit_block(&blank(node_a));
        });

        assert!(node_a.get_transaction(family.a().hash()) == TxStatus::pending());
        // tx_b should remain in tx-pool
        // assert!(node_a.get_transaction(family.b().hash()) == TxStatus::unknown());
        let tx_pool_info = node_a.rpc_client().tx_pool_info();
        assert_eq!(tx_pool_info.pending.value(), 1);
    }
}
