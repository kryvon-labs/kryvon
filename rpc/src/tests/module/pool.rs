use kryvon_store::ChainStore;
use kryvon_test_chain_utils::{always_success_consensus, kryvon_testnet_consensus};
use kryvon_types::{
    core::{self, Capacity},
    packed::{self, CellInput, OutPoint},
    prelude::*,
};
use serde_json::json;

use crate::{
    module::pool::WellKnownScriptsOnlyValidator,
    tests::{RpcTestRequest, setup::setup_rpc_test_suite, spend_for_pool_test},
};

#[test]
fn test_default_outputs_validator() {
    let consensus = kryvon_testnet_consensus();
    let validator = WellKnownScriptsOnlyValidator;
    let code = consensus.sqisign_lock_code_hash();
    let valid = build_tx(&code, core::ScriptHashType::Data, vec![1; 32]);
    assert!(validator.validate(&valid).is_ok());
    for size in [0, 20, 31, 33] {
        assert!(
            validator
                .validate(&build_tx(&code, core::ScriptHashType::Data, vec![1; size]))
                .is_err()
        );
    }
    assert!(
        validator
            .validate(&build_tx(&code, core::ScriptHashType::Type, vec![1; 32]))
            .is_err()
    );
    assert!(
        validator
            .validate(&build_tx_with_type(
                &code,
                core::ScriptHashType::Data,
                vec![1; 32],
                &code,
                core::ScriptHashType::Data
            ))
            .is_err()
    );
    assert!(
        validator
            .validate(
                &valid
                    .as_advanced_builder()
                    .set_outputs_data(vec![
                        kryvon_types::bytes::Bytes::from_static(b"data").pack()
                    ])
                    .build()
            )
            .is_err()
    );
}

#[test]
#[ignore]
fn test_send_transaction_exceeded_maximum_ancestors_count() {
    const MAX_ANCESTORS_COUNT: usize = 3;
    let consensus = always_success_consensus();
    let genesis = consensus.genesis_hash();
    let config = kryvon_app_config::TxPoolConfig {
        max_ancestors_count: MAX_ANCESTORS_COUNT,
        ..Default::default()
    };
    let suite = setup_rpc_test_suite(20, Some(consensus), config);
    let store = suite.shared.store();
    let tip = store.get_tip_header().unwrap();
    let mut parent = store.get_block(&tip.hash()).unwrap().transactions()[0].clone();

    for i in 0..=MAX_ANCESTORS_COUNT {
        let tx = spend_for_pool_test(&parent, &genesis);
        let new_tx: kryvon_jsonrpc_types::Transaction = tx.data().into();
        let response = suite.rpc(&RpcTestRequest {
            id: 42,
            jsonrpc: "2.0".to_string(),
            method: "send_transaction".to_string(),
            params: vec![json!(new_tx), json!("passthrough")],
        });
        if i < MAX_ANCESTORS_COUNT {
            assert!(response.error.is_null(), "{:?}", response.error);
        } else {
            assert!(
                response
                    .error
                    .to_string()
                    .contains("PoolRejectedTransactionByMaxAncestorsCountLimit"),
                "{:?}",
                response.error,
            );
        }
        parent = tx;
    }
}

fn build_tx(
    code_hash: &packed::Byte32,
    hash_type: core::ScriptHashType,
    args: Vec<u8>,
) -> core::TransactionView {
    let lock = packed::ScriptBuilder::default()
        .code_hash(code_hash.clone())
        .hash_type(hash_type)
        .args(args)
        .build();
    core::TransactionBuilder::default()
        .input(CellInput::new(OutPoint::new([1; 32].pack(), 0), 0))
        .output(
            packed::CellOutput::new_builder()
                .capacity(Capacity::shannons(730_000_000))
                .lock(lock)
                .build(),
        )
        .output_data(packed::Bytes::default())
        .build()
}

fn build_tx_with_type(
    lock_code_hash: &packed::Byte32,
    lock_hash_type: core::ScriptHashType,
    lock_args: Vec<u8>,
    type_code_hash: &packed::Byte32,
    type_hash_type: core::ScriptHashType,
) -> core::TransactionView {
    let lock = packed::ScriptBuilder::default()
        .code_hash(lock_code_hash.clone())
        .hash_type(lock_hash_type)
        .args(lock_args)
        .build();
    let type_ = packed::ScriptBuilder::default()
        .code_hash(type_code_hash.clone())
        .hash_type(type_hash_type)
        .build();
    core::TransactionBuilder::default()
        .output(
            packed::CellOutput::new_builder()
                .lock(lock)
                .type_(Some(type_))
                .build(),
        )
        .output_data(packed::Bytes::default())
        .build()
}
