use crate::{Node, Setup, Spec};
use kryvon_crypto::transaction::SQISIGN_VERIFY_CYCLES;
use kryvon_types::{bytes::Bytes, core::Capacity, packed, prelude::*};

mod compact_layout;

pub struct NativeSqisignPayments;

impl Spec for NativeSqisignPayments {
    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.min_fee_rate = kryvon_types::core::FeeRate::from_u64(1000);
    }

    fn setup(&self) -> Setup {
        Setup {
            num_nodes: 2,
            ..Default::default()
        }
    }

    fn run(&self, nodes: &mut Vec<Node>) {
        let sender = &nodes[0];
        let receiver = &nodes[1];
        sender.mine(15);
        receiver.connect(sender);
        crate::node::waiting_for_sync(nodes);
        let payment = sender.new_transaction_spend_tip_cellbase();
        let output = payment
            .outputs()
            .get(0)
            .unwrap()
            .as_builder()
            .capacity(Capacity::shannons(730_000_000))
            .build();
        let input_capacity: Capacity = sender.get_tip_block().transactions()[0]
            .outputs()
            .get(0)
            .unwrap()
            .capacity()
            .into();
        let output_capacity: Capacity = output.capacity().into();
        let change = input_capacity
            .safe_sub(output_capacity)
            .unwrap()
            .safe_sub(Capacity::shannons(403))
            .unwrap();
        let change = output.clone().as_builder().capacity(change).build();
        let payment = sender.sign_payment(
            payment
                .as_advanced_builder()
                .set_outputs(vec![output.clone(), change.clone()])
                .set_outputs_data(vec![Bytes::new().pack(), Bytes::new().pack()])
                .build(),
        );
        compact_layout::inspect(sender, &payment);
        let below_minimum = sender.sign_payment(
            payment
                .as_advanced_builder()
                .set_outputs(vec![
                    output
                        .clone()
                        .as_builder()
                        .capacity(Capacity::shannons(729_999_999))
                        .build(),
                    change
                        .clone()
                        .as_builder()
                        .capacity(
                            Capacity::from(change.capacity())
                                .safe_add(Capacity::one())
                                .unwrap(),
                        )
                        .build(),
                ])
                .build(),
        );
        let rejected = sender
            .submit_transaction_with_result(&below_minimum)
            .unwrap_err()
            .to_string();
        assert!(
            rejected.contains("InsufficientCellCapacity"),
            "Expected capacity rejection: {rejected}"
        );
        assert_eq!(
            sender
                .rpc_client()
                .estimate_cycles(payment.data().into())
                .cycles
                .value(),
            SQISIGN_VERIFY_CYCLES
        );

        let mut witnesses: Vec<_> = payment.witnesses().into_iter().collect();
        let mut altered = witnesses[0].raw_data().to_vec();
        *altered.last_mut().unwrap() ^= 1;
        witnesses[0] = Bytes::from(altered).pack();
        let tampered = payment
            .as_advanced_builder()
            .set_witnesses(witnesses)
            .build();
        assert!(sender.submit_transaction_with_result(&tampered).is_err());
        let with_data = payment
            .as_advanced_builder()
            .set_outputs_data(vec![
                Bytes::from_static(b"data").pack(),
                Bytes::new().pack(),
            ])
            .build();
        assert!(sender.submit_transaction_with_result(&with_data).is_err());

        let low_change: Capacity = change.capacity().into();
        let low_fee = sender.sign_payment(
            payment
                .as_advanced_builder()
                .set_outputs(vec![
                    output,
                    change
                        .as_builder()
                        .capacity(low_change.safe_add(Capacity::shannons(1)).unwrap())
                        .build(),
                ])
                .build(),
        );
        let rejected = sender
            .submit_transaction_with_result(&low_fee)
            .unwrap_err()
            .to_string();
        assert!(
            rejected.contains("-1104"),
            "Expected low-fee rejection: {rejected}"
        );
        let hash = sender.submit_transaction(&payment);
        kryvon_logger::info!(
            "Minimum fee boundary: 402 quarks rejected; 403 quarks accepted; 0.73 KRVN output valid"
        );
        assert!(
            crate::utils::wait_until(30, || {
                receiver.rpc_client().get_transaction(hash.clone()).cycles
                    == Some(SQISIGN_VERIFY_CYCLES.into())
            }),
            "Signed payment was not relayed to the second node"
        );
        sender.mine_until_transaction_confirm(&hash);
        crate::node::waiting_for_sync(nodes);
        assert_eq!(
            sender.get_tip_block().hash(),
            receiver.get_tip_block().hash()
        );
        assert_eq!(
            receiver.get_transaction(hash.clone()).status,
            kryvon_jsonrpc_types::Status::Committed
        );
        compact_layout::relay_wide_payment(sender, receiver);
        sender.disconnect(receiver);
        assert!(sender.rpc_client().get_peers().is_empty());
        assert!(receiver.rpc_client().get_peers().is_empty());
        nodes[1].stop_gracefully();
        nodes[1].start();
        let response = nodes[1].rpc_client().get_transaction(hash);
        let Some(kryvon_jsonrpc_types::Either::Left(stored)) =
            response.transaction.map(|tx| tx.inner)
        else {
            panic!("Committed compact payment missing after restart");
        };
        let stored: packed::Transaction = stored.inner.into();
        assert_eq!(stored.as_slice(), payment.data().as_slice());
        kryvon_logger::info!(
            "Compact payment confirmed on both nodes and preserved after database restart"
        );
    }
}
