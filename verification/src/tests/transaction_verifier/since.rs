fn verify_since(
    rtx: Arc<ResolvedTransaction>,
    median_time_context: MockMedianTime,
    block_number: BlockNumber,
    epoch_number: EpochNumber,
) -> Result<(), Error> {
    let parent_hash = Arc::new(median_time_context.get_last_block_hash());
    let consensus = Arc::new(
        ConsensusBuilder::default()
            .median_time_block_count(11)
            .build(),
    );
    let tx_env = {
        let epoch = EpochNumberWithFraction::new(epoch_number, 0, 10);
        let header = HeaderView::new_advanced_builder()
            .number(block_number)
            .epoch(epoch)
            .parent_hash(parent_hash.as_ref().to_owned())
            .build();
        Arc::new(TxVerifyEnv::new_commit(&header))
    };
    SinceVerifier::new(rtx, consensus, median_time_context, tx_env).verify()
}

#[test]
fn test_since() {
    let valids = vec![
        0x0000_0000_0000_0001,
        0x2000_0000_0000_0001,
        0x4000_0000_0000_0001,
        0x8000_0000_0000_0001,
        0xa000_0000_0000_0001,
        0xc000_0000_0000_0001,
    ];

    for v in valids.into_iter() {
        let since = Since(v);
        assert!(since.flags_is_valid());
    }

    let invalids = vec![
        0x0100_0000_0000_0001,
        0x1000_0000_0000_0001,
        0xd000_0000_0000_0001,
    ];

    for v in invalids.into_iter() {
        let since = Since(v);
        assert!(!since.flags_is_valid());
    }
}

fn create_tx_with_lock(since: u64) -> TransactionView {
    TransactionBuilder::default()
        .inputs(vec![CellInput::new(
            OutPoint::new(h256!("0x1").into(), 0),
            since,
        )])
        .build()
}

fn create_resolve_tx_with_transaction_info(
    tx: &TransactionView,
    transaction_info: TransactionInfo,
) -> Arc<ResolvedTransaction> {
    Arc::new(ResolvedTransaction {
        transaction: tx.clone(),
        resolved_cell_deps: Vec::new(),
        resolved_inputs: vec![
            CellMetaBuilder::from_cell_output(
                CellOutput::new_builder()
                    .capacity(capacity_bytes!(50))
                    .build(),
                Bytes::new(),
            )
            .transaction_info(transaction_info)
            .build(),
        ],
        resolved_dep_groups: vec![],
    })
}

#[test]
fn test_invalid_since_verify() {
    // use remain flags
    let tx = create_tx_with_lock(0x0100_0000_0000_0001);
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert_error_eq!(
        verify_since(rtx, median_time_context, 5, 1).unwrap_err(),
        TransactionError::InvalidSince { index: 0 },
    );
}

#[test]
fn test_timestamp_since_millis_overflow_is_invalid() {
    for flag in &[
        0x4000_0000_0000_0000u64, // absolute & time
        0xc000_0000_0000_0000u64, // relative & time
    ] {
        let tx = create_tx_with_lock(*flag | (u64::MAX / 1000 + 1));
        let median_time_context = MockMedianTime::new(vec![0; 11]);
        let rtx = create_resolve_tx_with_transaction_info(
            &tx,
            median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
        );

        assert_error_eq!(
            verify_since(rtx, median_time_context, 5, 1).unwrap_err(),
            TransactionError::InvalidSince { index: 0 },
        );
    }
}

#[test]
fn test_valid_zero_length_since() {
    // use remain flags
    let tx = create_tx_with_lock(0xa000_0000_0000_0000);
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert!(verify_since(rtx, median_time_context, 5, 1).is_ok(),);
}

#[test]
fn test_fraction_epoch_since_verify() {
    let tx = create_tx_with_lock(0x2000_0a00_0500_0010);
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );
    let consensus = Arc::new(
        ConsensusBuilder::default()
            .median_time_block_count(MOCK_MEDIAN_TIME_COUNT)
            .build(),
    );

    let block_number = 11;
    let parent_hash = Arc::new(median_time_context.get_block_hash(block_number - 1));

    let tx_env = {
        let epoch = EpochNumberWithFraction::new(16, 1, 10);
        let header = HeaderView::new_advanced_builder()
            .number(block_number)
            .epoch(epoch)
            .parent_hash(parent_hash.as_ref().to_owned())
            .build();
        Arc::new(TxVerifyEnv::new_commit(&header))
    };
    let result = SinceVerifier::new(
        Arc::clone(&rtx),
        Arc::clone(&consensus),
        median_time_context.clone(),
        tx_env,
    )
    .verify();
    assert_error_eq!(result.unwrap_err(), TransactionError::Immature { index: 0 });

    let tx_env = {
        let epoch = EpochNumberWithFraction::new(16, 5, 10);
        let header = HeaderView::new_advanced_builder()
            .number(block_number)
            .epoch(epoch)
            .parent_hash(parent_hash.as_ref().to_owned())
            .build();
        Arc::new(TxVerifyEnv::new_commit(&header))
    };
    let result =
        SinceVerifier::new(rtx, Arc::clone(&consensus), median_time_context, tx_env).verify();
    assert!(result.is_ok());
}

#[test]
fn test_fraction_epoch_since_rejects_invalid_indices() {
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let transaction_info =
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1);
    let tx1 = create_tx_with_lock(0x2000_0a00_0f00_000f);
    let rtx1 = create_resolve_tx_with_transaction_info(&tx1, transaction_info.clone());
    let tx2 = create_tx_with_lock(0x2000_0a00_0500_0010);
    let rtx2 = create_resolve_tx_with_transaction_info(&tx2, transaction_info);

    let tx_env = {
        let block_number = 11;
        let epoch = EpochNumberWithFraction::new(16, 5, 10);
        let parent_hash = Arc::new(median_time_context.get_block_hash(block_number - 1));
        let header = HeaderView::new_advanced_builder()
            .number(block_number)
            .epoch(epoch)
            .parent_hash(parent_hash.as_ref().to_owned())
            .build();
        Arc::new(TxVerifyEnv::new_commit(&header))
    };
    {
        let consensus = Arc::new(
            ConsensusBuilder::default()
                .median_time_block_count(MOCK_MEDIAN_TIME_COUNT)
                .build(),
        );

        let result = SinceVerifier::new(
            rtx1,
            Arc::clone(&consensus),
            median_time_context.clone(),
            Arc::clone(&tx_env),
        )
        .verify();
        assert_error_eq!(
            result.unwrap_err(),
            TransactionError::InvalidSince { index: 0 }
        );

        let result = SinceVerifier::new(rtx2, consensus, median_time_context, tx_env).verify();
        assert!(result.is_ok(), "result = {result:?}");
    }
}

#[test]
pub fn test_absolute_block_number_lock() {
    // absolute lock until block number 0xa
    let tx = create_tx_with_lock(0x0000_0000_0000_000a);
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert_error_eq!(
        verify_since(Arc::clone(&rtx), median_time_context.clone(), 5, 1).unwrap_err(),
        TransactionError::Immature { index: 0 },
    );
    // spent after 10 height
    assert!(verify_since(rtx, median_time_context, 10, 1).is_ok());
}

#[test]
pub fn test_absolute_epoch_number_lock() {
    // absolute lock until epoch number 0xa
    let tx = create_tx_with_lock(0x2000_0100_0000_000a);
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert_error_eq!(
        verify_since(Arc::clone(&rtx), median_time_context.clone(), 5, 1).unwrap_err(),
        TransactionError::Immature { index: 0 },
    );
    // spent after 10 epoch
    assert!(verify_since(rtx, median_time_context, 100, 10).is_ok());
}

#[test]
pub fn test_relative_timestamp_lock() {
    // relative lock timestamp lock
    let tx = create_tx_with_lock(0xc000_0000_0000_0002);
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert_error_eq!(
        verify_since(Arc::clone(&rtx), median_time_context, 4, 1).unwrap_err(),
        TransactionError::Immature { index: 0 },
    );

    // spent after 1024 seconds
    // fake median time: 1124
    let median_time_context =
        MockMedianTime::new(vec![0, 100_000, 1_124_000, 2_000_000, 3_000_000]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );
    assert!(verify_since(rtx, median_time_context, 4, 1).is_ok());
}

#[test]
pub fn test_relative_epoch() {
    // next epoch
    let tx = create_tx_with_lock(0xa000_1000_0000_0002);
    let median_time_context = MockMedianTime::new(vec![0; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert_error_eq!(
        verify_since(Arc::clone(&rtx), median_time_context.clone(), 4, 1).unwrap_err(),
        TransactionError::Immature { index: 0 },
    );

    assert!(verify_since(rtx, median_time_context, 4, 2).is_ok());
}

#[test]
pub fn test_since_both() {
    // both
    let tx = TransactionBuilder::default()
        .inputs(vec![
            // absolute lock until epoch number 0xa
            CellInput::new(OutPoint::new(h256!("0x1").into(), 0), 0x0000_0000_0000_000a),
            // relative lock until after 2 blocks
            CellInput::new(OutPoint::new(h256!("0x1").into(), 0), 0xc000_0000_0000_0002),
        ])
        .build();
    // spent after 1024 seconds and 4 blocks (less than 10 blocks)
    // fake median time: 1124
    let median_time_context =
        MockMedianTime::new(vec![0, 100_000, 1_124_000, 2_000_000, 3_000_000]);

    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert_error_eq!(
        verify_since(Arc::clone(&rtx), median_time_context, 4, 1).unwrap_err(),
        TransactionError::Immature { index: 0 },
    );
    // spent after 1024 seconds and 10 blocks
    // fake median time: 1124
    let median_time_context = MockMedianTime::new(vec![
        0, 1, 2, 3, 4, 100_000, 1_124_000, 2_000_000, 3_000_000, 4_000_000, 5_000_000, 6_000_000,
    ]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert!(verify_since(rtx, median_time_context, 10, 1).is_ok());
}

#[test]
fn test_since_overflow() {
    // use max value for each flag
    for flag in &[
        0b0000_0000u64, // absolute & block
        0b1000_0000u64, // relative & block
        0b0100_0000u64, // absolute & time
        0b1100_0000u64, // relative & time
    ] {
        let tx = create_tx_with_lock((flag << 56) + 0xffff_ffff_ffffu64);
        let median_time_context = MockMedianTime::new(vec![0; 11]);
        let rtx = create_resolve_tx_with_transaction_info(
            &tx,
            median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
        );

        assert_error_eq!(
            verify_since(Arc::clone(&rtx), median_time_context, 5, 1).unwrap_err(),
            TransactionError::Immature { index: 0 },
        );
    }

    for flag in &[
        0b0010_0000u64, // absolute & epoch
        0b1010_0000u64, // relative & epoch
    ] {
        let tx = create_tx_with_lock((flag << 56) + 0xffff_ffff_ffffu64);
        let median_time_context = MockMedianTime::new(vec![0; 11]);
        let rtx = create_resolve_tx_with_transaction_info(
            &tx,
            median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
        );

        assert_error_eq!(
            verify_since(rtx, median_time_context, 5, 1).unwrap_err(),
            TransactionError::InvalidSince { index: 0 },
        );
    }
}

#[test]
fn test_since_timestamp_metric_overflow() {
    for since in [
        0x40ff_ffff_ffff_ffffu64, // absolute timestamp with max 56-bit value
        0xc0ff_ffff_ffff_ffffu64, // relative timestamp with max 56-bit value
    ] {
        let tx = create_tx_with_lock(since);
        let median_time_context = MockMedianTime::new(vec![0; 11]);
        let rtx = create_resolve_tx_with_transaction_info(
            &tx,
            median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
        );

        assert_error_eq!(
            verify_since(rtx, median_time_context, 5, 1).unwrap_err(),
            TransactionError::InvalidSince { index: 0 },
        );
    }
}

#[test]
fn test_relative_since_timestamp_add_overflow() {
    let tx = create_tx_with_lock(0xc000_0000_0000_0000 | (u64::MAX / 1000));
    let median_time_context = MockMedianTime::new(vec![1000; 11]);
    let rtx = create_resolve_tx_with_transaction_info(
        &tx,
        median_time_context.get_transaction_info(1, EpochNumberWithFraction::new(0, 0, 10), 1),
    );

    assert_error_eq!(
        verify_since(rtx, median_time_context, 5, 1).unwrap_err(),
        TransactionError::InvalidSince { index: 0 },
    );
}
