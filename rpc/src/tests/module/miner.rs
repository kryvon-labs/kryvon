use crate::tests::{RpcTestRequest, setup, spend_for_pool_test};
use kryvon_store::ChainStore;
use kryvon_test_chain_utils::always_success_consensus;
use serde_json::json;
use std::{sync::Arc, thread::sleep, time::Duration};

#[test]
#[ignore]
fn test_get_block_template_cache() {
    let suite = setup(always_success_consensus());
    // block template cache will expire when new uncle block is added to the chain
    {
        let response_old = suite.rpc(&RpcTestRequest {
            id: 42,
            jsonrpc: "2.0".to_string(),
            method: "get_block_template".to_string(),
            params: vec![],
        });

        let store = suite.shared.store();
        let tip = store.get_tip_header().unwrap();
        let parent = store.get_block(&tip.parent_hash()).unwrap();
        let fork_block = parent
            .as_advanced_builder()
            .header(
                parent
                    .header()
                    .as_advanced_builder()
                    .timestamp(parent.header().timestamp() + 1)
                    .build(),
            )
            .build();
        suite
            .chain_controller
            .blocking_process_block(Arc::new(fork_block))
            .expect("processing new block should be ok");

        assert_eq!(response_old.result["uncles"].to_string(), "[]");
        sleep(Duration::from_secs(4));
        let response_new = suite.rpc(&RpcTestRequest {
            id: 42,
            jsonrpc: "2.0".to_string(),
            method: "get_block_template".to_string(),
            params: vec![],
        });
        assert_ne!(response_new.result["uncles"].to_string(), "[]");
    }

    // block template cache will expire when new transaction is added to the pool
    {
        let response_old = suite.rpc(&RpcTestRequest {
            id: 42,
            jsonrpc: "2.0".to_string(),
            method: "get_block_template".to_string(),
            params: vec![],
        });

        let store = suite.shared.store();
        let tip = store.get_tip_header().unwrap();
        let tip_block = store.get_block(&tip.hash()).unwrap();
        let tx = spend_for_pool_test(
            &tip_block.transactions()[0],
            &suite.shared.consensus().genesis_hash(),
        );

        let new_tx: kryvon_jsonrpc_types::Transaction = tx.data().into();
        let submitted = suite.rpc(&RpcTestRequest {
            id: 42,
            jsonrpc: "2.0".to_string(),
            method: "send_transaction".to_string(),
            params: vec![json!(new_tx), json!("passthrough")],
        });

        assert!(submitted.error.is_null(), "{:?}", submitted.error);
        assert_eq!(response_old.result["proposals"].to_string(), "[]");
        sleep(Duration::from_secs(4));
        let response_new = suite.rpc(&RpcTestRequest {
            id: 42,
            jsonrpc: "2.0".to_string(),
            method: "get_block_template".to_string(),
            params: vec![],
        });
        assert_ne!(response_new.result["proposals"].to_string(), "[]");
    }
}
