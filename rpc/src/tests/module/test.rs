#![allow(clippy::inconsistent_digit_grouping)]

use kryvon_chain_spec::consensus::build_genesis_epoch_ext;
use kryvon_store::ChainStore;
use kryvon_test_chain_utils::always_success_consensus;
use kryvon_types::{core::EpochNumberWithFraction, utilities::DIFF_TWO};

use crate::tests::{RpcTestRequest, RpcTestSuite, setup};

const GENESIS_EPOCH_LENGTH: u64 = 30;

#[test]
fn test_generate_epochs() {
    let suite = setup_rpc();
    assert_eq!(
        get_current_epoch(&suite),
        EpochNumberWithFraction::new(0, 20, GENESIS_EPOCH_LENGTH)
    );

    for delta in [
        "0x1",
        "0x10000000001",
        "0x20001000000",
        "0x20003000000",
        "0x20000000000",
    ] {
        let start = get_current_epoch(&suite);
        let increment: kryvon_jsonrpc_types::Uint64 = serde_json::from_value(delta.into()).unwrap();
        let target = start.to_rational()
            + EpochNumberWithFraction::from_full_value(increment.value()).to_rational();
        let response = suite.rpc(&RpcTestRequest {
            id: 42,
            jsonrpc: "2.0".to_string(),
            method: "generate_epochs".to_string(),
            params: vec![delta.into()],
        });
        assert!(response.error.is_null(), "{:?}", response.error);
        let end = get_current_epoch(&suite);
        let reported: kryvon_jsonrpc_types::Uint64 =
            serde_json::from_value(response.result).unwrap();
        assert_eq!(reported.value(), end.full_value());
        if target == start.to_rational() {
            assert_eq!(end, start);
        } else {
            let store = suite.shared.store();
            let tip = store.get_tip_header().unwrap();
            let previous = store.get_block_header(&tip.parent_hash()).unwrap();
            assert!(previous.epoch().to_rational() < target);
            assert!(end.to_rational() >= target);
        }
    }
}

#[test]
fn test_rpc_tcp() {
    use tokio::runtime::Runtime;

    let suite = setup_rpc();
    let rt = Runtime::new().unwrap();
    let res = rt.block_on(suite.tcp(&RpcTestRequest {
        id: 42,
        jsonrpc: "2.0".to_string(),
        method: "generate_epochs".to_string(),
        params: vec!["0x20000000000".into()],
    }));
    assert!(res.is_ok());
    assert_eq!(res.unwrap().result, "0x1e0014000000");
}

#[test]
fn test_rpc_batch_request_limit() {
    let suite = setup_rpc();
    let single_request = RpcTestRequest {
        id: 42,
        jsonrpc: "2.0".to_string(),
        method: "get_tip_block_number".to_string(),
        params: vec![],
    };

    let mut batch_request = vec![];
    for _i in 0..1001 {
        batch_request.push(single_request.clone());
    }

    // exceed limit with 1001
    let res = suite.rpc_batch(&batch_request);
    assert!(res.is_err());
    eprintln!("res: {:?}", res);

    // batch request will success with 1000
    batch_request.remove(0);
    let res = suite.rpc_batch(&batch_request);
    assert!(res.is_ok());
}

// setup a chain for integration test rpc
fn setup_rpc() -> RpcTestSuite {
    const DEFAULT_EPOCH_DURATION_TARGET: u64 = 240;
    const DEFAULT_ORPHAN_RATE_TARGET: (u32, u32) = (1, 40);
    let epoch_ext = build_genesis_epoch_ext(
        DIFF_TWO,
        GENESIS_EPOCH_LENGTH,
        DEFAULT_EPOCH_DURATION_TARGET,
        DEFAULT_ORPHAN_RATE_TARGET,
    );
    let mut consensus = always_success_consensus();
    consensus.genesis_epoch_ext = epoch_ext;
    consensus.epoch_duration_target = 240;
    consensus.permanent_difficulty_in_dummy = true;

    setup(consensus)
}

fn get_current_epoch(suite: &RpcTestSuite) -> EpochNumberWithFraction {
    let store = suite.shared.store();
    let tip_block_number = store.get_tip_header().unwrap().number();
    store
        .get_current_epoch_ext()
        .unwrap()
        .number_with_fraction(tip_block_number)
}
