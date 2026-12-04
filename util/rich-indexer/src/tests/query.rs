use super::*;

use kryvon_indexer_sync::{CustomFilters, Pool};
use kryvon_jsonrpc_types::{IndexerRange, IndexerSearchKeyFilter, IndexerTx};
use kryvon_types::{
    H256,
    bytes::Bytes,
    core::{
        BlockBuilder, Capacity, EpochNumberWithFraction, HeaderBuilder, ScriptHashType,
        TransactionBuilder, capacity_bytes,
    },
    packed::{self, CellInput, CellOutputBuilder, OutPoint, Script, ScriptBuilder},
};

use std::sync::{Arc, RwLock};

#[tokio::test]
async fn test_query_tip() {
    let pool = connect_sqlite(MEMORY_DB).await;
    let indexer = AsyncRichIndexerHandle::new(pool.clone(), None, usize::MAX);
    let res = indexer.get_indexer_tip().await.unwrap();
    assert!(res.is_none());

    insert_blocks(pool.clone()).await;
    let res = indexer.get_indexer_tip().await.unwrap().unwrap();
    assert_eq!(9, res.block_number.value());
    let tip: kryvon_types::core::BlockView = read_block_view(9, BLOCK_DIR.to_owned()).into();
    assert_eq!(res.block_hash, tip.hash().into());
}

#[tokio::test]
async fn get_cells() {
    let pool = connect_sqlite(MEMORY_DB).await;
    let indexer = AsyncRichIndexerHandle::new(pool.clone(), None, usize::MAX);
    let res = indexer.get_indexer_tip().await.unwrap();
    assert!(res.is_none());

    insert_blocks(pool.clone()).await;

    let lock_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .hash_type(ScriptHashType::Data)
        .args(hex::decode("62e907b15cbf27d5425399ebf6f0fb50ebb88f18").expect("Decoding failed"))
        .build();
    let search_key = IndexerSearchKey {
        script: lock_script.into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let cells = indexer
        .get_cells(search_key, IndexerOrder::Asc, 100u32.into(), None)
        .await
        .unwrap();
    assert_eq!(cells.objects.len(), 1);

    let lock_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .hash_type(ScriptHashType::Data)
        .args(hex::decode("62e907b15cbf").expect("Decoding failed"))
        .build();
    let search_key = IndexerSearchKey {
        script: lock_script.into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Prefix),
        filter: Some(IndexerSearchKeyFilter {
            script_len_range: Some(IndexerRange::new(0, 1)),
            output_data_len_range: Some(IndexerRange::new(0u64, 10u64)),
            output_capacity_range: Some(IndexerRange::new(
                840_000_000_000_000_000_u64,
                840_000_000_100_000_000_u64,
            )),
            block_range: Some(IndexerRange::new(0u64, 10u64)),
            ..Default::default()
        }),
        with_data: Some(false),
        group_by_transaction: None,
    };
    let cells = indexer
        .get_cells(
            search_key,
            IndexerOrder::Asc,
            100u32.into(),
            Some(Into::<packed::Bytes>::into([5u8, 0, 0, 0, 0, 0, 0, 0]).into()),
        )
        .await
        .unwrap();

    assert_eq!(cells.objects.len(), 1);
    assert_eq!(
        cells.last_cursor,
        JsonBytes::from_vec(vec![7u8, 0, 0, 0, 0, 0, 0, 0])
    );

    let cell = &cells.objects[0];
    assert_eq!(cell.block_number, 0u64.into());
    assert_eq!(cell.tx_index, 0u32.into());
    assert_eq!(cell.out_point.index, 6u32.into());
    assert_eq!(cell.output.type_, None);
    assert_eq!(cell.output_data, None);

    let type_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x00000000000000000000000000000000000000000000000000545950455f4944"
        ))
        .hash_type(ScriptHashType::Type)
        .args(
            h256!("0xb2a8500929d6a1294bf9bf1bf565f549fa4a5f1316a3306ad3d4783e64bcf626").as_bytes(),
        )
        .build();
    let lock_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .hash_type(ScriptHashType::Data)
        .args(vec![].as_slice())
        .build();
    let lock_script_len = extract_raw_data(&lock_script).len() as u64;
    let search_key = IndexerSearchKey {
        script: type_script.into(),
        script_type: IndexerScriptType::Type,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: Some(IndexerSearchKeyFilter {
            script: Some(lock_script.into()),
            script_len_range: Some(IndexerRange::new(lock_script_len, lock_script_len + 1)),
            output_capacity_range: Some(IndexerRange::new(
                1_600_000_000_000_u64,
                1_600_100_000_000_u64,
            )),
            block_range: Some(IndexerRange::new(0u64, 1u64)),
            ..Default::default()
        }),
        with_data: Some(false),
        group_by_transaction: None,
    };
    let cells = indexer
        .get_cells(
            search_key,
            IndexerOrder::Asc,
            10u32.into(),
            Some(Into::<packed::Bytes>::into([1u8, 0, 0, 0, 0, 0, 0, 0]).into()),
        )
        .await
        .unwrap();
    assert_eq!(cells.objects.len(), 1);
}

#[tokio::test]
async fn get_cells_filter_data() {
    let pool = connect_sqlite(MEMORY_DB).await;
    let indexer = AsyncRichIndexerHandle::new(pool.clone(), None, usize::MAX);
    let res = indexer.get_indexer_tip().await.unwrap();
    assert!(res.is_none());

    insert_blocks(pool.clone()).await;

    let search_key = IndexerSearchKey {
        script: ScriptBuilder::default()
            .code_hash(h256!(
                "0x00000000000000000000000000000000000000000000000000545950455f4944"
            ))
            .hash_type(ScriptHashType::Type)
            .args(
                hex::decode("b2a8500929d6a1294bf9bf1bf565f549fa4a5f1316a3306ad3d4783e64bcf626")
                    .expect("Decoding failed"),
            )
            .build()
            .into(),
        script_type: IndexerScriptType::Type,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: Some(IndexerSearchKeyFilter {
            output_data: Some(JsonBytes::from_vec(vec![127, 69, 76])),
            output_data_filter_mode: Some(IndexerSearchMode::Prefix),
            block_range: Some(IndexerRange::new(0u64, u64::MAX)),
            ..Default::default()
        }),
        with_data: Some(false),
        group_by_transaction: None,
    };
    let cells = indexer
        .get_cells(
            search_key,
            IndexerOrder::Asc,
            100u32.into(),
            Some(Into::<packed::Bytes>::into([2u8, 0, 0, 0, 0, 0, 0, 0]).into()),
        )
        .await
        .unwrap();

    assert_eq!(cells.objects.len(), 1);
    assert_eq!(
        cells.last_cursor,
        JsonBytes::from_vec(vec![3u8, 0, 0, 0, 0, 0, 0, 0])
    );

    let cell = &cells.objects[0];
    assert_eq!(cell.block_number, 0u64.into());
    assert_eq!(cell.tx_index, 0u32.into());
    assert_eq!(cell.out_point.index, 2u32.into());
    assert_eq!(cell.output_data, None);
}

#[tokio::test]
async fn get_cells_by_cursor() {
    let pool = connect_sqlite(MEMORY_DB).await;
    let indexer = AsyncRichIndexerHandle::new(pool.clone(), None, usize::MAX);
    let res = indexer.get_indexer_tip().await.unwrap();
    assert!(res.is_none());

    insert_blocks(pool.clone()).await;

    let lock_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .hash_type(ScriptHashType::Data)
        .args(hex::decode("").expect("Decoding failed"))
        .build();
    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let first_query_cells = indexer
        .get_cells(
            search_key,
            IndexerOrder::Asc,
            3u32.into(),
            Some(Into::<packed::Bytes>::into([0u8, 0, 0, 0, 0, 0, 0, 0]).into()),
        )
        .await
        .unwrap();

    assert_eq!(first_query_cells.objects.len(), 3);
    assert_eq!(
        first_query_cells.last_cursor,
        JsonBytes::from_vec(vec![3u8, 0, 0, 0, 0, 0, 0, 0])
    );

    // query using last_cursor
    let search_key = IndexerSearchKey {
        script: lock_script.into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let second_query_cells = indexer
        .get_cells(
            search_key,
            IndexerOrder::Asc,
            100u32.into(),
            Some(first_query_cells.last_cursor),
        )
        .await
        .unwrap();

    assert_eq!(second_query_cells.objects.len(), 4);
}

#[tokio::test]
async fn get_transactions_ungrouped() {
    let pool = connect_sqlite(MEMORY_DB).await;
    let indexer = AsyncRichIndexerHandle::new(pool.clone(), None, usize::MAX);

    insert_blocks(pool).await;

    let lock_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .hash_type(ScriptHashType::Data)
        .args(hex::decode("").expect("Decoding failed"))
        .build();

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: Some(IndexerSearchKeyFilter {
            block_range: Some(IndexerRange::new(0, 1)),
            ..Default::default()
        }),
        with_data: Some(false),
        group_by_transaction: None,
    };
    let txs = indexer
        .get_transactions(search_key, IndexerOrder::Asc, 4u32.into(), None)
        .await
        .unwrap();
    assert_eq!(4, txs.objects.len());

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let txs = indexer
        .get_transactions(
            search_key,
            IndexerOrder::Asc,
            4u32.into(),
            Some(txs.last_cursor),
        )
        .await
        .unwrap();
    assert_eq!(3, txs.objects.len());

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let txs = indexer
        .get_transactions(search_key, IndexerOrder::Asc, 100u32.into(), None)
        .await
        .unwrap();
    assert_eq!(7, txs.objects.len());

    let lock_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649"
        ))
        .hash_type(ScriptHashType::Data)
        .args(hex::decode("b73961e46d9eb118d3de1d1e8f30b3af7bbf3160").expect("Decoding failed"))
        .build();
    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let txs = indexer
        .get_transactions(search_key, IndexerOrder::Asc, 1u32.into(), None)
        .await
        .unwrap();
    assert_eq!(1, txs.objects.len());

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let txs = indexer
        .get_transactions(
            search_key,
            IndexerOrder::Asc,
            1u32.into(),
            Some(txs.last_cursor),
        )
        .await
        .unwrap();
    assert_eq!(1, txs.objects.len());

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: None,
    };
    let txs = indexer
        .get_transactions(search_key, IndexerOrder::Asc, 100u32.into(), None)
        .await
        .unwrap();
    assert_eq!(2, txs.objects.len());
}

#[tokio::test]
async fn get_transactions_grouped() {
    let pool = connect_sqlite(MEMORY_DB).await;
    let indexer = AsyncRichIndexerHandle::new(pool.clone(), None, usize::MAX);

    insert_blocks(pool).await;

    let lock_script = ScriptBuilder::default()
        .code_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .hash_type(ScriptHashType::Data)
        .args(hex::decode("").expect("Decoding failed"))
        .build();

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: Some(IndexerSearchKeyFilter {
            block_range: Some(IndexerRange::new(0, 1)),
            ..Default::default()
        }),
        with_data: Some(false),
        group_by_transaction: Some(true),
    };
    let txs = indexer
        .get_transactions(search_key, IndexerOrder::Asc, 100u32.into(), None)
        .await
        .unwrap();
    assert_eq!(2, txs.objects.len());

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: Some(IndexerSearchKeyFilter {
            block_range: Some(IndexerRange::new(0u64, u64::MAX)),
            ..Default::default()
        }),
        with_data: Some(false),
        group_by_transaction: Some(true),
    };
    let txs = indexer
        .get_transactions(search_key, IndexerOrder::Asc, 1u32.into(), None)
        .await
        .unwrap();
    assert_eq!(1, txs.objects.len());
    match &txs.objects[0] {
        IndexerTx::Grouped(tx_with_cells) => {
            assert_eq!(5, tx_with_cells.cells.len());
        }
        _ => panic!("unexpected transaction type"),
    }

    let search_key = IndexerSearchKey {
        script: lock_script.clone().into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: None,
        with_data: Some(false),
        group_by_transaction: Some(true),
    };
    let txs = indexer
        .get_transactions(
            search_key,
            IndexerOrder::Asc,
            1u32.into(),
            Some(txs.last_cursor),
        )
        .await
        .unwrap();
    assert_eq!(1, txs.objects.len());
    match &txs.objects[0] {
        IndexerTx::Grouped(tx_with_cells) => {
            assert_eq!(2, tx_with_cells.cells.len());
        }
        _ => panic!("unexpected transaction type"),
    }
}

#[tokio::test]
async fn get_cells_capacity() {
    let pool = connect_sqlite(MEMORY_DB).await;
    let indexer = AsyncRichIndexerHandle::new(pool.clone(), None, usize::MAX);

    insert_blocks(pool).await;

    let search_key = IndexerSearchKey {
        script: ScriptBuilder::default()
            .code_hash(h256!(
                "0x9bd7e06f3ecf4be0f2fcd2188b23f1b9fcc88e5d4b65a8637b17723bbda3cce8"
            ))
            .hash_type(ScriptHashType::Type)
            .args(hex::decode("57ccb07be6875f61d93636b0ee11b675494627d2").expect("Decoding failed"))
            .build()
            .into(),
        script_type: IndexerScriptType::Lock,
        script_search_mode: Some(IndexerSearchMode::Exact),
        filter: Some(IndexerSearchKeyFilter {
            script_len_range: Some(IndexerRange::new(0, 1)),
            block_range: Some(IndexerRange::new(0, 1)),
            ..Default::default()
        }),
        with_data: None,
        group_by_transaction: None,
    };

    let capacity = indexer
        .get_cells_capacity(search_key)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(839957834700000000, capacity.capacity.value());

    let search_key = IndexerSearchKey {
        script: ScriptBuilder::default()
            .code_hash(h256!(
                "0x00000000000000000000000000000000000000000000000000545950455f4944"
            ))
            .hash_type(ScriptHashType::Type)
            .args(
                hex::decode("500929d6a1294bf9bf1bf565f549fa4a5f1316a3306ad3d4783e64bc")
                    .expect("Decoding failed"),
            )
            .build()
            .into(),
        script_type: IndexerScriptType::Type,
        script_search_mode: Some(IndexerSearchMode::Partial),
        filter: Some(IndexerSearchKeyFilter {
            output_data: Some(JsonBytes::from_vec(vec![127, 69, 76])),
            output_data_filter_mode: Some(IndexerSearchMode::Prefix),
            ..Default::default()
        }),
        with_data: Some(false),
        group_by_transaction: None,
    };
    let capacity = indexer
        .get_cells_capacity(search_key)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(1600000000000, capacity.capacity.value());
}

mod filters;
mod rpc;

fn extract_raw_data(script: &Script) -> Vec<u8> {
    [
        script.code_hash().as_slice(),
        script.hash_type().as_slice(),
        &script.args().raw_data(),
    ]
    .concat()
}
