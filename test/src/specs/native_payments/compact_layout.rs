//! Verifies the production compact payload through the native RPC.
use crate::Node;
use kryvon_crypto::transaction::{SQISIGN_VERIFY_CYCLES, validate_payment_outputs};
use kryvon_types::{core::TransactionView, packed, prelude::*};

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
