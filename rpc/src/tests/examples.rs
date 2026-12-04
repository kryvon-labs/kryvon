use super::{RpcTestRequest, setup::setup_rpc_test_suite, spend_for_pool_test};
use kryvon_jsonrpc_types::{Status, Transaction, TransactionView};
use kryvon_store::ChainStore;
use kryvon_types::H256;
use pretty_assertions::assert_eq;
use serde_json::json;

#[test]
fn test_rpc_native_transaction() {
    let suite = setup_rpc_test_suite(20, None, Default::default());
    let store = suite.shared.store();
    let tip = store.get_tip_header().unwrap();
    let block = store.get_block(&tip.hash()).unwrap();
    let tx = spend_for_pool_test(
        &block.transactions()[0],
        &suite.shared.consensus().genesis_hash(),
    );
    let hash: H256 = tx.hash().into();
    let payment: Transaction = tx.data().into();

    let submission = suite.rpc(&RpcTestRequest {
        id: 42,
        jsonrpc: "2.0".to_string(),
        method: "send_transaction".to_string(),
        params: vec![json!(payment)],
    });
    assert!(submission.error.is_null(), "{}", submission.error);
    assert_eq!(submission.result, json!(hash));

    let lookup = suite.rpc(&RpcTestRequest {
        id: 43,
        jsonrpc: "2.0".to_string(),
        method: "get_transaction".to_string(),
        params: vec![json!(hash)],
    });
    assert!(lookup.error.is_null(), "{}", lookup.error);
    let expected: TransactionView = tx.into();
    assert_eq!(lookup.result["transaction"], json!(expected));
    assert_eq!(lookup.result["tx_status"]["status"], json!(Status::Pending));
}
