use crate::utils::wait_until;
use crate::{Node, Spec};
use kryvon_jsonrpc_types::Either;
use kryvon_logger::info;
use kryvon_types::{core::FeeRate, packed, prelude::*};

pub struct SendLowFeeRateTx;

impl Spec for SendLowFeeRateTx {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        node0.mine_until_out_bootstrap_period();
        let tx_hash_0 = node0.generate_transaction();
        let ret = wait_until(10, || {
            node0
                .rpc_client()
                .get_transaction(tx_hash_0.clone())
                .transaction
                .is_some()
        });
        assert!(ret, "send tx should success");
        let tx = {
            if let Either::Left(tx) = node0
                .rpc_client()
                .get_transaction(tx_hash_0.clone())
                .transaction
                .unwrap()
                .inner
            {
                packed::Transaction::from(tx.inner).into_view()
            } else {
                panic!("get transaction view failed");
            }
        };

        let capacity = tx.outputs_capacity().unwrap();

        info!("Generate zero fee rate tx");
        let tx_low_fee = node0.new_transaction_with_since_capacity(tx_hash_0.clone(), 0, capacity);
        let error = node0
            .submit_transaction_with_result(&tx_low_fee)
            .unwrap_err();
        assert!(error.to_string().contains("min fee rate"), "{error}");

        info!("Generate normal fee rate tx");
        let tx_high_fee = node0.new_transaction_with_since_capacity(
            tx_hash_0,
            0,
            capacity.safe_sub(1000u32).unwrap(),
        );
        node0.submit_transaction(&tx_high_fee);
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_fee_rate = FeeRate::from_u64(1_000);
    }
}
