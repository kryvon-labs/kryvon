use super::*;
use crate::store::RocksdbStore;
use faster_hex::hex_decode;
use kryvon_indexer_sync::IndexerSync;
use kryvon_jsonrpc_types::{IndexerRange, IndexerSearchKeyFilter};
use kryvon_types::{
    H256,
    bytes::Bytes,
    core::{
        BlockBuilder, Capacity, EpochNumberWithFraction, HeaderBuilder, ScriptHashType,
        TransactionBuilder, capacity_bytes,
    },
    packed::{CellInput, CellOutputBuilder, OutPoint, Script, ScriptBuilder},
};

fn new_store(prefix: &str) -> RocksdbStore {
    let tmp_dir = tempfile::Builder::new().prefix(prefix).tempdir().unwrap();
    RocksdbStore::new(
        &RocksdbStore::default_options(),
        tmp_dir.path().to_str().unwrap(),
    )
    // Indexer::new(store, 10, 1)
}

#[test]
fn timeout_iter() {
    let vec = vec![1, 2, 3, 4, 5];
    let mut iter = TimeoutIterator::new(vec.into_iter(), Duration::from_millis(1));
    std::thread::sleep(Duration::from_millis(2));
    assert_eq!(iter.next(), None);
    assert!(iter.is_timed_out());
}

#[test]
fn rpc() {
    let store: RocksdbStore = new_store("rpc");
    let pool = Arc::new(RwLock::new(Pool::default()));
    let indexer = Indexer::new(store.clone(), 10, 100, None, CustomFilters::new(None, None));
    let rpc = IndexerHandle {
        store,
        pool: Some(Arc::clone(&pool)),
        request_limit: usize::MAX,
        timeout_limit: Duration::from_secs(u64::MAX),
    };

    // setup test data
    let lock_script1 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(b"lock_script1".to_vec()))
        .build();

    let lock_script2 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Type)
        .args(Bytes::from(b"lock_script2".to_vec()))
        .build();

    let type_script1 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(b"type_script1".to_vec()))
        .build();

    let type_script2 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Type)
        .args(Bytes::from(b"type_script2".to_vec()))
        .build();

    let cellbase0 = TransactionBuilder::default()
        .input(CellInput::new_cellbase_input(0))
        .witness(Script::default().into_witness())
        .output(
            CellOutputBuilder::default()
                .capacity(capacity_bytes!(1000))
                .lock(lock_script1.clone())
                .build(),
        )
        .output_data(Bytes::default())
        .build();

    let tx00 = TransactionBuilder::default()
        .output(
            CellOutputBuilder::default()
                .capacity(capacity_bytes!(1000))
                .lock(lock_script1.clone())
                .type_(Some(type_script1.clone()))
                .build(),
        )
        .output_data(Bytes::default())
        .build();

    let tx01 = TransactionBuilder::default()
        .output(
            CellOutputBuilder::default()
                .capacity(capacity_bytes!(2000))
                .lock(lock_script2.clone())
                .type_(Some(type_script2.clone()))
                .build(),
        )
        .output_data(Bytes::default())
        .build();

    let block0 = BlockBuilder::default()
        .transaction(cellbase0)
        .transaction(tx00.clone())
        .transaction(tx01.clone())
        .header(HeaderBuilder::default().number(0).build())
        .build();

    indexer.append(&block0).unwrap();

    let (mut pre_tx0, mut pre_tx1, mut pre_block) = (tx00, tx01, block0);
    let total_blocks = 255;
    for i in 1..total_blocks {
        let cellbase = TransactionBuilder::default()
            .input(CellInput::new_cellbase_input(i + 1))
            .witness(Script::default().into_witness())
            .output(
                CellOutputBuilder::default()
                    .capacity(capacity_bytes!(1000))
                    .lock(lock_script1.clone())
                    .build(),
            )
            .output_data(Bytes::from(i.to_string()))
            .build();

        pre_tx0 = TransactionBuilder::default()
            .input(CellInput::new(OutPoint::new(pre_tx0.hash(), 0), 0))
            .output(
                CellOutputBuilder::default()
                    .capacity(capacity_bytes!(1000))
                    .lock(lock_script1.clone())
                    .type_(Some(type_script1.clone()))
                    .build(),
            )
            .output_data(Bytes::default())
            .build();

        pre_tx1 = TransactionBuilder::default()
            .input(CellInput::new(OutPoint::new(pre_tx1.hash(), 0), 0))
            .output(
                CellOutputBuilder::default()
                    .capacity(capacity_bytes!(2000))
                    .lock(lock_script2.clone())
                    .type_(Some(type_script2.clone()))
                    .build(),
            )
            .output_data(Bytes::default())
            .build();

        pre_block = BlockBuilder::default()
            .transaction(cellbase)
            .transaction(pre_tx0.clone())
            .transaction(pre_tx1.clone())
            .header(
                HeaderBuilder::default()
                    .number(pre_block.number() + 1)
                    .parent_hash(pre_block.hash())
                    .epoch(EpochNumberWithFraction::new(
                        pre_block.number() + 1,
                        pre_block.number(),
                        1000,
                    ))
                    .build(),
            )
            .build();

        indexer.append(&pre_block).unwrap();
    }

    // test get_tip rpc
    let tip = rpc.get_indexer_tip().unwrap().unwrap();
    assert_eq!(Into::<H256>::into(pre_block.hash()), tip.block_hash);
    assert_eq!(pre_block.number(), tip.block_number.value());

    // test get_cells rpc
    let cells_page_1 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            None,
        )
        .unwrap();
    let cells_page_2 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                with_data: Some(false),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            Some(cells_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize + 1,
        cells_page_1.objects.len() + cells_page_2.objects.len(),
        "total size should be cellbase cells count + 1 (last block live cell)"
    );

    let output_data: packed::Bytes = cells_page_1.objects[10].output_data.clone().unwrap().into();
    assert_eq!(
        output_data.raw_data().to_vec(),
        b"10",
        "block #10 cellbase output_data should be 10"
    );

    assert!(
        cells_page_2.objects[10].output_data.is_none(),
        "cellbase output_data should be none when the params with_data is false"
    );

    let desc_cells_page_1 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Desc,
            150.into(),
            None,
        )
        .unwrap();

    let desc_cells_page_2 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Desc,
            150.into(),
            Some(desc_cells_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize + 1,
        desc_cells_page_1.objects.len() + desc_cells_page_2.objects.len(),
        "total size should be cellbase cells count + 1 (last block live cell)"
    );
    assert_eq!(
        desc_cells_page_1.objects.first().unwrap().out_point,
        cells_page_2.objects.last().unwrap().out_point
    );

    let filter_cells_page_1 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    block_range: Some(IndexerRange::new(100, 200)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            60.into(),
            None,
        )
        .unwrap();

    let filter_cells_page_2 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    block_range: Some(IndexerRange::new(100, 200)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            60.into(),
            Some(filter_cells_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        100,
        filter_cells_page_1.objects.len() + filter_cells_page_2.objects.len(),
        "total size should be filtered cellbase cells (100~199)"
    );

    let filter_empty_type_script_cells_page_1 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    script_len_range: Some(IndexerRange::new(0, 1)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            None,
        )
        .unwrap();

    let filter_empty_type_script_cells_page_2 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    script_len_range: Some(IndexerRange::new(0, 1)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            Some(filter_empty_type_script_cells_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize,
        filter_empty_type_script_cells_page_1.objects.len()
            + filter_empty_type_script_cells_page_2.objects.len(),
        "total size should be cellbase cells count (empty type script)"
    );

    // test get_transactions rpc
    let txs_page_1 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Asc,
            500.into(),
            None,
        )
        .unwrap();
    let txs_page_2 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Asc,
            500.into(),
            Some(txs_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize * 3 - 1,
        txs_page_1.objects.len() + txs_page_2.objects.len(),
        "total size should be cellbase tx count + total_block * 2 - 1 (genesis block only has one tx)"
    );

    let desc_txs_page_1 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Desc,
            500.into(),
            None,
        )
        .unwrap();
    let desc_txs_page_2 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Desc,
            500.into(),
            Some(desc_txs_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize * 3 - 1,
        desc_txs_page_1.objects.len() + desc_txs_page_2.objects.len(),
        "total size should be cellbase tx count + total_block * 2 - 1 (genesis block only has one tx)"
    );
    assert_eq!(
        desc_txs_page_1.objects.first().unwrap().tx_hash(),
        txs_page_2.objects.last().unwrap().tx_hash()
    );

    let filter_txs_page_1 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    block_range: Some(IndexerRange::new(100, 200)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            200.into(),
            None,
        )
        .unwrap();

    let filter_txs_page_2 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    block_range: Some(IndexerRange::new(100, 200)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            200.into(),
            Some(filter_txs_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        300,
        filter_txs_page_1.objects.len() + filter_txs_page_2.objects.len(),
        "total size should be filtered blocks count * 3 (100~199 * 3)"
    );

    // test get_transactions rpc group by tx hash
    let txs_page_1 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                group_by_transaction: Some(true),
                ..Default::default()
            },
            IndexerOrder::Asc,
            500.into(),
            None,
        )
        .unwrap();
    let txs_page_2 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                group_by_transaction: Some(true),
                ..Default::default()
            },
            IndexerOrder::Asc,
            500.into(),
            Some(txs_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize * 2,
        txs_page_1.objects.len() + txs_page_2.objects.len(),
        "total size should be cellbase tx count + total_block"
    );

    let desc_txs_page_1 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                group_by_transaction: Some(true),
                ..Default::default()
            },
            IndexerOrder::Desc,
            500.into(),
            None,
        )
        .unwrap();
    let desc_txs_page_2 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                group_by_transaction: Some(true),
                ..Default::default()
            },
            IndexerOrder::Desc,
            500.into(),
            Some(desc_txs_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize * 2,
        desc_txs_page_1.objects.len() + desc_txs_page_2.objects.len(),
        "total size should be cellbase tx count + total_block"
    );
    assert_eq!(
        desc_txs_page_1.objects.first().unwrap().tx_hash(),
        txs_page_2.objects.last().unwrap().tx_hash()
    );

    let filter_txs_page_1 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                group_by_transaction: Some(true),
                filter: Some(IndexerSearchKeyFilter {
                    block_range: Some(IndexerRange::new(100, 200)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            None,
        )
        .unwrap();

    let filter_txs_page_2 = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                group_by_transaction: Some(true),
                filter: Some(IndexerSearchKeyFilter {
                    block_range: Some(IndexerRange::new(100, 200)),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            Some(filter_txs_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        200,
        filter_txs_page_1.objects.len() + filter_txs_page_2.objects.len(),
        "total size should be filtered blocks count * 2 (100~199 * 2)"
    );

    // test get_cells_capacity rpc
    let capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script1.clone().into(),
            ..Default::default()
        })
        .unwrap()
        .unwrap();

    assert_eq!(
        capacity_bytes!(1000).as_u64() * (total_blocks + 1),
        capacity.capacity.value(),
        "cellbases + last block live cell"
    );

    let capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script2.into(),
            ..Default::default()
        })
        .unwrap()
        .unwrap();

    assert_eq!(
        capacity_bytes!(2000).as_u64(),
        capacity.capacity.value(),
        "last block live cell"
    );

    // test get_cells rpc with tx-pool overlay
    let pool_tx = TransactionBuilder::default()
        .input(CellInput::new(OutPoint::new(pre_tx0.hash(), 0), 0))
        .output(
            CellOutputBuilder::default()
                .capacity(capacity_bytes!(1000))
                .lock(lock_script1.clone())
                .type_(Some(type_script1))
                .build(),
        )
        .output_data(Bytes::default())
        .build();
    pool.write().unwrap().new_transaction(&pool_tx);

    let cells_page_1 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            None,
        )
        .unwrap();
    let cells_page_2 = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Asc,
            150.into(),
            Some(cells_page_1.last_cursor),
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize,
        cells_page_1.objects.len() + cells_page_2.objects.len(),
        "total size should be cellbase cells count (last block live cell was consumed by a pending tx in the pool)"
    );

    // test get_cells_capacity rpc with tx-pool overlay
    let capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script1.into(),
            ..Default::default()
        })
        .unwrap()
        .unwrap();

    assert_eq!(
        capacity_bytes!(1000).as_u64() * total_blocks,
        capacity.capacity.value(),
        "cellbases (last block live cell was consumed by a pending tx in the pool)"
    );
}

mod filters;
