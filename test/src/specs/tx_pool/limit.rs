use crate::{Node, Spec, util::transaction::payment_chain};
use kryvon_logger::info;
use kryvon_types::core::FeeRate;
use std::{thread::sleep, time::Duration};

pub struct SizeLimit;

const MAX_MEM_SIZE_FOR_SIZE_LIMIT: usize = 2000;

impl Spec for SizeLimit {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node = &nodes[0];

        info!("Generate DEFAULT_TX_PROPOSAL_WINDOW block on node");
        node.mine_until_out_bootstrap_period();

        info!("Generate 1 tx on node");
        let mut txs_hash = Vec::new();
        let tx = node.new_transaction_spend_tip_cellbase();
        let mut hash = node.submit_transaction(&tx);
        txs_hash.push(hash.clone());

        let tx_pool_info = node.get_tip_tx_pool_info();
        let one_tx_size = tx_pool_info.total_tx_size.value();
        let one_tx_cycles = tx_pool_info.total_tx_cycles.value();

        info!(
            "one_tx_cycles: {}, one_tx_size: {}",
            one_tx_cycles, one_tx_size
        );

        assert!(MAX_MEM_SIZE_FOR_SIZE_LIMIT as u64 > one_tx_size * 2);

        let max_tx_num = (MAX_MEM_SIZE_FOR_SIZE_LIMIT as u64) / one_tx_size;

        info!("Generate as much as possible txs on : {}", max_tx_num);
        (0..(max_tx_num - 1)).for_each(|_| {
            let tx = node.new_transaction(hash.clone());
            hash = node.rpc_client().send_transaction(tx.data().into());
            txs_hash.push(hash.clone());
            sleep(Duration::from_millis(10));
        });

        info!("The next tx reach size limit");
        let _tx = node.new_transaction(hash);
        node.assert_tx_pool_serialized_size((max_tx_num) * one_tx_size);
        let last =
            node.mine_with_blocking(|template| template.proposals.len() != max_tx_num as usize);
        node.assert_tx_pool_serialized_size(max_tx_num * one_tx_size);
        node.mine_with_blocking(|template| template.number.value() != (last + 1));
        node.mine_with_blocking(|template| template.transactions.len() != max_tx_num as usize);
        node.assert_tx_pool_serialized_size(0);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.max_tx_pool_size = MAX_MEM_SIZE_FOR_SIZE_LIMIT;
        config.tx_pool.min_fee_rate = FeeRate::zero();
    }
}

pub struct TxPoolLimitAncestorCount;

const MAX_ANCESTORS: usize = 1001;

impl Spec for TxPoolLimitAncestorCount {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node = &nodes[0];
        node.mine_until_out_bootstrap_period();
        let chain = payment_chain(
            node,
            node.new_transaction_spend_tip_cellbase(),
            MAX_ANCESTORS + 1,
        );

        for tx in &chain[..MAX_ANCESTORS] {
            node.submit_transaction(tx);
        }

        let last = chain.last().unwrap();
        let error = node.submit_transaction_with_result(last).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Transaction exceeded maximum ancestors count limit"),
            "{error}"
        );
        node.assert_tx_pool_size(MAX_ANCESTORS as u64, 0);

        node.mine_until_transaction_confirm(&chain[0].hash());
        node.submit_transaction(last);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.max_ancestors_count = MAX_ANCESTORS;
    }
}
