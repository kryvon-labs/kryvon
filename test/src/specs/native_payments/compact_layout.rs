//! Verifies the production compact payload through the native RPC.
use crate::Node;
use kryvon_crypto::transaction::{SQISIGN_VERIFY_CYCLES, validate_payment_outputs};
use kryvon_types::{
    core::{Capacity, TransactionBuilder, TransactionView},
    packed,
    prelude::*,
};

pub(super) fn inspect(node: &Node, payment: &TransactionView) {
    validate_payment_outputs(&payment.data()).unwrap();
    assert_eq!(payment.inputs().len(), 1);
    assert_eq!(payment.outputs().len(), 2);
    let data = payment.data();
    let raw = data.raw().compact_body().unwrap();
    assert_eq!(raw.len(), 116);
    assert_eq!(data.as_slice().len(), 399);
    assert_eq!(data.serialized_size_in_block(), 403);
    assert_eq!(&data.as_slice()[..116], raw);
    let decoded = packed::Transaction::from_slice(data.as_slice()).unwrap();
    assert_eq!(
        decoded.clone().as_builder().build().as_slice(),
        data.as_slice()
    );
    assert_eq!(decoded.calc_tx_hash(), payment.hash());
    assert_eq!(decoded.calc_witness_hash(), payment.witness_hash());
    assert_eq!(
        node.rpc_client()
            .estimate_cycles(decoded.into())
            .cycles
            .value(),
        SQISIGN_VERIFY_CYCLES
    );
    std::fs::write("/tmp/kryvon-compact-payment.bin", data.as_slice()).unwrap();
    kryvon_logger::info!(
        "Production compact payment: raw=116 bytes, signed=399 bytes, block-accounted=403 bytes"
    );
}

pub(super) fn relay_wide_payment(sender: &Node, receiver: &Node) {
    let first = sender.get_tip_block().number() + 1;
    sender.mine(25);
    let mut total = Capacity::zero();
    let mut funding = TransactionBuilder::default();
    for number in first..first + 25 {
        let block = sender.get_block_by_number(number);
        let cellbase = &block.transactions()[0];
        let capacity = Capacity::from(cellbase.outputs().get(0).unwrap().capacity());
        total = total.safe_add(capacity).unwrap();
        funding = funding.input(packed::CellInput::new(
            packed::OutPoint::new(cellbase.hash(), 0),
            0,
        ));
    }

    let template = sender
        .new_transaction_spend_tip_cellbase()
        .outputs()
        .get(0)
        .unwrap();
    let minimum = Capacity::shannons(730_000_000);
    let fee = Capacity::shannons(50_000);
    let change = total
        .safe_sub(minimum.safe_mul(255u64).unwrap())
        .unwrap()
        .safe_sub(fee)
        .unwrap();
    let outputs = (0..256).map(|index| {
        let capacity = if index == 255 { change } else { minimum };
        template.clone().as_builder().capacity(capacity).build()
    });
    let funding = sender.sign_payment(
        funding
            .outputs(outputs)
            .outputs_data(vec![packed::Bytes::default(); 256])
            .build(),
    );
    let funding_hash = sender.submit_transaction(&funding);
    sender.mine_until_transaction_confirm(&funding_hash);

    let inputs = (0..256)
        .map(|index| packed::CellInput::new(packed::OutPoint::new(funding_hash.clone(), index), 0));
    let payment = sender.sign_payment(
        TransactionBuilder::default()
            .inputs(inputs)
            .output(
                template
                    .as_builder()
                    .capacity(total.safe_sub(fee).unwrap().safe_sub(fee).unwrap())
                    .build(),
            )
            .output_data(packed::Bytes::default())
            .build(),
    );
    let hash = sender.submit_transaction(&payment);
    assert!(crate::utils::wait_until(30, || {
        receiver.rpc_client().get_transaction(hash.clone()).cycles
            == Some(SQISIGN_VERIFY_CYCLES.into())
    }));
    sender.mine_until_transaction_confirm(&hash);
    assert!(crate::utils::wait_until(30, || {
        receiver.get_transaction(hash.clone()).status == kryvon_jsonrpc_types::Status::Committed
    }));
}
