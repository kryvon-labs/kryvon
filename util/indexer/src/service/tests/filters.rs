use super::*;

#[test]
fn script_search_mode_rpc() {
    let store = new_store("script_search_mode_rpc");
    let indexer = Indexer::new(store.clone(), 10, 100, None, CustomFilters::new(None, None));
    let rpc = IndexerHandle {
        store,
        pool: None,
        request_limit: usize::MAX,
        timeout_limit: Duration::from_secs(u64::MAX),
    };

    // setup test data
    let lock_script1 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Type)
        .args(Bytes::from(b"lock_script1".to_vec()))
        .build();

    let lock_script11 = ScriptBuilder::default()
        .code_hash(lock_script1.code_hash())
        .hash_type(ScriptHashType::Type)
        .args(Bytes::from(b"lock_script11".to_vec()))
        .build();

    let type_script1 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(b"type_script1".to_vec()))
        .build();

    let type_script11 = ScriptBuilder::default()
        .code_hash(type_script1.code_hash())
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(b"type_script11".to_vec()))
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
                .lock(lock_script11.clone())
                .type_(Some(type_script11.clone()))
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
                    .lock(lock_script11.clone())
                    .type_(Some(type_script11.clone()))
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

    // test get_cells rpc with prefix search mode
    let cells = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize + 2,
        cells.objects.len(),
        "total size should be cellbase cells count + 2 (last block live cell: lock_script1 and lock_script11)"
    );

    // test get_cells rpc with exact search mode
    let cells = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                script_search_mode: Some(IndexerSearchMode::Exact),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize + 1,
        cells.objects.len(),
        "total size should be cellbase cells count + 1 (last block live cell: lock_script1)"
    );

    // test get_transactions rpc with exact search mode
    let txs = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                script_search_mode: Some(IndexerSearchMode::Exact),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize * 3 - 1,
        txs.objects.len(),
        "total size should be cellbase tx count + total_block * 2 - 1 (genesis block only has one tx)"
    );

    // test get_transactions rpc group by tx hash with exact search mode
    let txs = rpc
        .get_transactions(
            IndexerSearchKey {
                script: lock_script1.clone().into(),
                script_search_mode: Some(IndexerSearchMode::Exact),
                group_by_transaction: Some(true),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();

    assert_eq!(
        total_blocks as usize * 2,
        txs.objects.len(),
        "total size should be cellbase tx count + total_block"
    );

    // test get_cells_capacity rpc with exact search mode
    let capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script1.clone().into(),
            script_search_mode: Some(IndexerSearchMode::Exact),
            ..Default::default()
        })
        .unwrap()
        .unwrap();

    assert_eq!(
        capacity_bytes!(1000).as_u64() * (total_blocks + 1),
        capacity.capacity.value(),
        "cellbases + last block live cell"
    );

    // test get_cells_capacity rpc with prefix search mode (by default)
    let capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script1.into(),
            ..Default::default()
        })
        .unwrap()
        .unwrap();

    assert_eq!(
        capacity_bytes!(1000).as_u64() * (total_blocks + 1) + capacity_bytes!(2000).as_u64(),
        capacity.capacity.value()
    );
}

#[test]
fn test_request_limit() {
    let store = new_store("script_search_mode_rpc");
    let rpc = IndexerHandle {
        store,
        pool: None,
        request_limit: 2,
        timeout_limit: Duration::from_secs(u64::MAX),
    };

    let lock_script1 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Type)
        .args(Bytes::from(b"lock_script1".to_vec()))
        .build();
    let data = [0u8; 7];
    let res = rpc.get_cells(
        IndexerSearchKey {
            script: lock_script1.into(),
            filter: Some(IndexerSearchKeyFilter {
                output_data: Some(JsonBytes::from_vec(data.to_vec())),
                output_data_filter_mode: Some(IndexerSearchMode::Prefix),
                ..Default::default()
            }),
            ..Default::default()
        },
        IndexerOrder::Asc,
        1000.into(),
        None,
    );
    assert!(res.is_err())
}

#[test]
fn output_data_filter_mode_rpc() {
    let store = new_store("script_search_mode_rpc");
    let indexer = Indexer::new(store.clone(), 10, 100, None, CustomFilters::new(None, None));
    let rpc = IndexerHandle {
        store,
        pool: None,
        request_limit: usize::MAX,
        timeout_limit: Duration::from_secs(u64::MAX),
    };

    // setup test data
    let lock_script1 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Type)
        .args(Bytes::from(b"lock_script1".to_vec()))
        .build();

    let lock_script11 = ScriptBuilder::default()
        .code_hash(lock_script1.code_hash())
        .hash_type(ScriptHashType::Type)
        .args(Bytes::from(b"lock_script11".to_vec()))
        .build();

    let type_script1 = ScriptBuilder::default()
        .code_hash(H256(rand::random()))
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(b"type_script1".to_vec()))
        .build();

    let type_script11 = ScriptBuilder::default()
        .code_hash(type_script1.code_hash())
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(b"type_script11".to_vec()))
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
                .lock(lock_script1)
                .type_(Some(type_script1))
                .build(),
        )
        .output_data(Bytes::default())
        .build();

    let mut data = [0u8; 7];
    hex_decode("62e907b15cbfaa".as_bytes(), &mut data).unwrap();
    let tx01 = TransactionBuilder::default()
        .output(
            CellOutputBuilder::default()
                .capacity(capacity_bytes!(2000))
                .lock(lock_script11.clone())
                .type_(Some(type_script11))
                .build(),
        )
        .output_data(data.to_vec())
        .build();

    let block0 = BlockBuilder::default()
        .transaction(cellbase0)
        .transaction(tx00)
        .transaction(tx01)
        .header(HeaderBuilder::default().number(0).build())
        .build();

    indexer.append(&block0).unwrap();

    // test get_cells rpc with output_data Prefix search mode
    let mut data = [0u8; 1];
    hex_decode("62".as_bytes(), &mut data).unwrap();
    let cells = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script11.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    output_data: Some(JsonBytes::from_vec(data.to_vec())),
                    output_data_filter_mode: Some(IndexerSearchMode::Prefix),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();
    assert_eq!(1, cells.objects.len(),);

    // test get_cells rpc with output_data Prefix search mode
    let cells = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script11.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    output_data: Some(JsonBytes::from_vec(vec![])),
                    output_data_filter_mode: Some(IndexerSearchMode::Prefix),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();
    assert_eq!(1, cells.objects.len(),);

    // test get_cells rpc with output_data Partial search mode
    let mut data = [0u8; 3];
    hex_decode("e907b1".as_bytes(), &mut data).unwrap();
    let cells = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script11.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    output_data: Some(JsonBytes::from_vec(data.to_vec())),
                    output_data_filter_mode: Some(IndexerSearchMode::Partial),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();
    assert_eq!(1, cells.objects.len(),);

    // test get_cells rpc with output_data Exact search mode
    let mut data = [0u8; 7];
    hex_decode("62e907b15cbfaa".as_bytes(), &mut data).unwrap();
    let cells = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script11.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    output_data: Some(JsonBytes::from_vec(data.to_vec())),
                    output_data_filter_mode: Some(IndexerSearchMode::Exact),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();
    assert_eq!(1, cells.objects.len(),);

    // test get_cells rpc with output_data Partial search mode
    let cells = rpc
        .get_cells(
            IndexerSearchKey {
                script: lock_script11.clone().into(),
                filter: Some(IndexerSearchKeyFilter {
                    output_data: Some(JsonBytes::from_vec(vec![])),
                    output_data_filter_mode: Some(IndexerSearchMode::Partial),
                    ..Default::default()
                }),
                ..Default::default()
            },
            IndexerOrder::Asc,
            1000.into(),
            None,
        )
        .unwrap();
    assert_eq!(1, cells.objects.len(),);

    // test get_cells_capacity rpc with output_data Exact search mode
    let mut data = [0u8; 7];
    hex_decode("62e907b15cbfaa".as_bytes(), &mut data).unwrap();
    let cells_capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script11.clone().into(),
            filter: Some(IndexerSearchKeyFilter {
                output_data: Some(JsonBytes::from_vec(data.to_vec())),
                output_data_filter_mode: Some(IndexerSearchMode::Exact),
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    let capacity: u64 = cells_capacity.unwrap().capacity.into();
    assert_eq!(capacity_bytes!(2000).as_u64(), capacity);

    // test get_cells_capacity rpc with output_data Prefix search mode
    let mut data = [0u8; 6];
    hex_decode("62e907b15cbf".as_bytes(), &mut data).unwrap();
    let cells_capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script11.clone().into(),
            filter: Some(IndexerSearchKeyFilter {
                output_data: Some(JsonBytes::from_vec(data.to_vec())),
                output_data_filter_mode: Some(IndexerSearchMode::Prefix),
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    let capacity: u64 = cells_capacity.unwrap().capacity.into();
    assert_eq!(capacity_bytes!(2000).as_u64(), capacity);

    // test get_cells_capacity rpc with output_data Prefix search mode
    let cells_capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script11.clone().into(),
            filter: Some(IndexerSearchKeyFilter {
                output_data: Some(JsonBytes::from_vec(vec![])),
                output_data_filter_mode: Some(IndexerSearchMode::Prefix),
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    let capacity: u64 = cells_capacity.unwrap().capacity.into();
    assert_eq!(capacity_bytes!(2000).as_u64(), capacity);

    // test get_cells_capacity rpc with output_data Partial search mode
    let mut data = [0u8; 2];
    hex_decode("5cbf".as_bytes(), &mut data).unwrap();
    let cells_capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script11.clone().into(),
            filter: Some(IndexerSearchKeyFilter {
                output_data: Some(JsonBytes::from_vec(data.to_vec())),
                output_data_filter_mode: Some(IndexerSearchMode::Partial),
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    let capacity: u64 = cells_capacity.unwrap().capacity.into();
    assert_eq!(capacity_bytes!(2000).as_u64(), capacity);

    // test get_cells_capacity rpc with output_data Partial search mode
    let cells_capacity = rpc
        .get_cells_capacity(IndexerSearchKey {
            script: lock_script11.into(),
            filter: Some(IndexerSearchKeyFilter {
                output_data: Some(JsonBytes::from_vec(vec![])),
                output_data_filter_mode: Some(IndexerSearchMode::Partial),
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    let capacity: u64 = cells_capacity.unwrap().capacity.into();
    assert_eq!(capacity_bytes!(2000).as_u64(), capacity);
}
