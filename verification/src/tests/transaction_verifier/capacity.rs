#[test]
pub fn test_empty() {
    let transaction = TransactionBuilder::default().build();
    let verifier = EmptyVerifier::new(&transaction);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::Empty {
            inner: TransactionErrorSource::Inputs,
        }
    );
}

#[test]
pub fn test_version() {
    let transaction = TransactionBuilder::default()
        .version(TX_VERSION + 1)
        .build();
    let verifier = VersionVerifier::new(&transaction, TX_VERSION);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::MismatchedVersion {
            expected: 0,
            actual: 1
        },
    );
}

#[test]
pub fn test_exceeded_maximum_block_bytes() {
    let data: Bytes = vec![1; 500].into();
    let transaction = TransactionBuilder::default()
        .output(
            CellOutput::new_builder()
                .capacity(capacity_bytes!(50))
                .build(),
        )
        .output_data(data)
        .build();
    let verifier = SizeVerifier::new(&transaction, 100);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::ExceededMaximumBlockBytes {
            actual: 662,
            limit: 100
        },
    );
}

#[test]
pub fn test_unknown_hash_type_output_lock() {
    let transaction = TransactionBuilder::default()
        .output(
            CellOutput::new_builder()
                .lock(Script::default().as_builder().hash_type(3).build())
                .build(),
        )
        .build();
    let verifier = ScriptHashTypeVerifier::new(&transaction);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::InvalidScriptHashType {
            hash_type: 3.into(),
        },
    );
}

#[test]
pub fn test_not_enabled_hash_type_output_lock() {
    let transaction = TransactionBuilder::default()
        .output(
            CellOutput::new_builder()
                .lock(
                    Script::default()
                        .as_builder()
                        .hash_type(ScriptHashType::Data3)
                        .build(),
                )
                .build(),
        )
        .build();
    let verifier = ScriptHashTypeVerifier::new(&transaction);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::ScriptHashTypeNotPermitted {
            hash_type: ScriptHashType::Data3.into(),
        },
    );
}

#[test]
pub fn test_capacity_out_of_bound() {
    let data = Bytes::from(vec![1; 51]);
    let transaction = TransactionBuilder::default()
        .output(
            CellOutput::new_builder()
                .capacity(capacity_bytes!(50))
                .build(),
        )
        .output_data(data)
        .build();

    let rtx = Arc::new(ResolvedTransaction {
        transaction,
        resolved_cell_deps: Vec::new(),
        resolved_inputs: vec![
            CellMetaBuilder::from_cell_output(
                CellOutput::new_builder()
                    .capacity(capacity_bytes!(50))
                    .build(),
                Bytes::new(),
            )
            .build(),
        ],
        resolved_dep_groups: vec![],
    });
    let verifier = CapacityVerifier::new(rtx);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::InsufficientCellCapacity {
            inner: TransactionErrorSource::Outputs,
            index: 0,
            capacity: capacity_bytes!(50),
            occupied_capacity: capacity_bytes!(92),
        }
    );
}

#[test]
pub fn ordinary_typed_inputs_cannot_bypass_value_conservation() {
    let input = CellOutput::new_builder().capacity(capacity_bytes!(100))
        .type_(Some(Script::default())).build();
    let transaction = TransactionBuilder::default()
        .input(CellInput::new(OutPoint::new(Byte32::zero(), 0), 0))
        .output(CellOutput::new_builder().capacity(capacity_bytes!(101)).build())
        .output_data(Bytes::new()).build();
    let rtx = Arc::new(ResolvedTransaction {
        transaction, resolved_cell_deps: vec![], resolved_dep_groups: vec![],
        resolved_inputs: vec![CellMetaBuilder::from_cell_output(input, Bytes::new()).build()],
    });
    assert_error_eq!(CapacityVerifier::new(rtx).verify().unwrap_err(),
        TransactionError::OutputsSumOverflow { inputs_sum: capacity_bytes!(100), outputs_sum: capacity_bytes!(101) });
}

#[test]
pub fn test_inputs_cellbase_maturity() {
    let transaction = TransactionBuilder::default().build();
    let output = CellOutput::new_builder()
        .capacity(capacity_bytes!(50))
        .build();
    let base_epoch = EpochNumberWithFraction::new(10, 0, 10);
    let cellbase_maturity = EpochNumberWithFraction::new(5, 0, 1);

    let rtx = Arc::new(ResolvedTransaction {
        transaction,
        resolved_cell_deps: Vec::new(),
        resolved_dep_groups: Vec::new(),
        resolved_inputs: vec![
            CellMetaBuilder::from_cell_output(output, Bytes::new())
                .transaction_info(TransactionInfo::new(30, base_epoch, Byte32::default(), 0))
                .build(),
        ],
    });

    let mut current_epoch = EpochNumberWithFraction::new(0, 0, 10);
    let threshold = cellbase_maturity.to_rational() + base_epoch.to_rational();
    while current_epoch.number() < cellbase_maturity.number() + base_epoch.number() + 5 {
        let verifier = MaturityVerifier::new(Arc::clone(&rtx), current_epoch, cellbase_maturity);
        let current = current_epoch.to_rational();
        if current < threshold {
            assert_error_eq!(
                verifier.verify().unwrap_err(),
                TransactionError::CellbaseImmaturity {
                    inner: TransactionErrorSource::Inputs,
                    index: 0
                },
                "base_epoch = {base_epoch}, current_epoch = {current_epoch}, cellbase_maturity = {cellbase_maturity}"
            );
        } else {
            assert!(
                verifier.verify().is_ok(),
                "base_epoch = {base_epoch}, current_epoch = {current_epoch}, cellbase_maturity = {cellbase_maturity}"
            );
        }
        {
            let number = current_epoch.number();
            let length = current_epoch.length();
            let index = current_epoch.index();
            current_epoch = if index == length {
                EpochNumberWithFraction::new(number + 1, 0, length)
            } else {
                EpochNumberWithFraction::new(number, index + 1, length)
            };
        }
    }
}

#[test]
fn test_ignore_genesis_cellbase_maturity() {
    let transaction = TransactionBuilder::default().build();
    let output = CellOutput::new_builder()
        .capacity(capacity_bytes!(50))
        .build();
    let base_epoch = EpochNumberWithFraction::new(0, 0, 10);
    let cellbase_maturity = EpochNumberWithFraction::new(5, 0, 1);
    // Transaction use genesis cellbase
    let rtx = Arc::new(ResolvedTransaction {
        transaction,
        resolved_cell_deps: Vec::new(),
        resolved_dep_groups: Vec::new(),
        resolved_inputs: vec![
            CellMetaBuilder::from_cell_output(output, Bytes::new())
                .transaction_info(TransactionInfo::new(0, base_epoch, Byte32::default(), 0))
                .build(),
        ],
    });

    let mut current_epoch = EpochNumberWithFraction::new(0, 0, 10);
    while current_epoch.number() < cellbase_maturity.number() + base_epoch.number() + 5 {
        let verifier = MaturityVerifier::new(Arc::clone(&rtx), current_epoch, cellbase_maturity);
        assert!(
            verifier.verify().is_ok(),
            "base_epoch = {base_epoch}, current_epoch = {current_epoch}, cellbase_maturity = {cellbase_maturity}"
        );
        {
            let number = current_epoch.number();
            let length = current_epoch.length();
            let index = current_epoch.index();
            current_epoch = if index == length {
                EpochNumberWithFraction::new(number + 1, 0, length)
            } else {
                EpochNumberWithFraction::new(number, index + 1, length)
            };
        }
    }
}

// deps immature verify
#[test]
pub fn test_deps_cellbase_maturity() {
    let transaction = TransactionBuilder::default().build();
    let output = CellOutput::new_builder()
        .capacity(capacity_bytes!(50))
        .build();

    let base_epoch = EpochNumberWithFraction::new(0, 0, 10);
    let cellbase_maturity = EpochNumberWithFraction::new(5, 0, 1);

    // The 1st dep is cellbase, the 2nd one is not.
    let rtx = Arc::new(ResolvedTransaction {
        transaction,
        resolved_cell_deps: vec![
            CellMetaBuilder::from_cell_output(output.clone(), Bytes::new())
                .transaction_info(TransactionInfo::new(30, base_epoch, Byte32::default(), 0))
                .build(),
            CellMetaBuilder::from_cell_output(output, Bytes::new())
                .transaction_info(TransactionInfo::new(40, base_epoch, Byte32::default(), 1))
                .build(),
        ],
        resolved_inputs: Vec::new(),
        resolved_dep_groups: vec![],
    });

    let mut current_epoch = EpochNumberWithFraction::new(0, 0, 10);
    let threshold = cellbase_maturity.to_rational() + base_epoch.to_rational();
    while current_epoch.number() < cellbase_maturity.number() + base_epoch.number() + 5 {
        let verifier = MaturityVerifier::new(Arc::clone(&rtx), current_epoch, cellbase_maturity);
        let current = current_epoch.to_rational();
        if current < threshold {
            assert_error_eq!(
                verifier.verify().unwrap_err(),
                TransactionError::CellbaseImmaturity {
                    inner: TransactionErrorSource::CellDeps,
                    index: 0
                },
                "base_epoch = {base_epoch}, current_epoch = {current_epoch}, cellbase_maturity = {cellbase_maturity}"
            );
        } else {
            assert!(
                verifier.verify().is_ok(),
                "base_epoch = {base_epoch}, current_epoch = {current_epoch}, cellbase_maturity = {cellbase_maturity}"
            );
        }
        {
            let number = current_epoch.number();
            let length = current_epoch.length();
            let index = current_epoch.index();
            current_epoch = if index == length {
                EpochNumberWithFraction::new(number + 1, 0, length)
            } else {
                EpochNumberWithFraction::new(number, index + 1, length)
            };
        }
    }
}

#[test]
pub fn test_capacity_invalid() {
    // The outputs capacity is 50 + 100 = 150
    let transaction = TransactionBuilder::default()
        .outputs(vec![
            CellOutput::new_builder()
                .capacity(capacity_bytes!(50))
                .build(),
            CellOutput::new_builder()
                .capacity(capacity_bytes!(100))
                .build(),
        ])
        .outputs_data(vec![Bytes::new().into(); 2])
        .build();

    // The inputs capacity is 49 + 100 = 149,
    // is less than outputs capacity
    let rtx = Arc::new(ResolvedTransaction {
        transaction,
        resolved_cell_deps: Vec::new(),
        resolved_inputs: vec![
            CellMetaBuilder::from_cell_output(
                CellOutput::new_builder()
                    .capacity(capacity_bytes!(49))
                    .build(),
                Bytes::new(),
            )
            .build(),
            CellMetaBuilder::from_cell_output(
                CellOutput::new_builder()
                    .capacity(capacity_bytes!(100))
                    .build(),
                Bytes::new(),
            )
            .build(),
        ],
        resolved_dep_groups: vec![],
    });
    let verifier = CapacityVerifier::new(rtx);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::OutputsSumOverflow {
            inputs_sum: capacity_bytes!(149),
            outputs_sum: capacity_bytes!(150),
        },
    );
}

#[derive(Clone)]
struct ContextualTestDataLoader;

impl CellDataProvider for ContextualTestDataLoader {
    fn get_cell_data(&self, _out_point: &OutPoint) -> Option<Bytes> {
        None
    }

    fn get_cell_data_hash(&self, _out_point: &OutPoint) -> Option<Byte32> {
        None
    }
}

impl HeaderProvider for ContextualTestDataLoader {
    fn get_header(&self, _hash: &Byte32) -> Option<HeaderView> {
        None
    }
}

impl ExtensionProvider for ContextualTestDataLoader {
    fn get_block_extension(&self, _hash: &Byte32) -> Option<kryvon_types::packed::Bytes> {
        None
    }
}

impl HeaderFieldsProvider for ContextualTestDataLoader {
    fn get_header_fields(&self, _hash: &Byte32) -> Option<HeaderFields> {
        None
    }
}

impl EpochProvider for ContextualTestDataLoader {
    fn get_epoch_ext(&self, _block_header: &HeaderView) -> Option<EpochExt> {
        None
    }

    fn get_block_hash(&self, _number: BlockNumber) -> Option<Byte32> {
        None
    }

    fn get_block_ext(&self, _block_hash: &Byte32) -> Option<BlockExt> {
        None
    }

    fn get_block_header(&self, _hash: &Byte32) -> Option<HeaderView> {
        None
    }
}

fn contextual_verifier_with_cached_script_cycles(
    input_capacity: Capacity,
    output_capacity: Capacity,
    cached_script_cycles: Cycle,
) -> ContextualTransactionVerifier<ContextualTestDataLoader> {
    let transaction = TransactionBuilder::default()
        .output(CellOutput::new_builder().capacity(output_capacity).build())
        .output_data(Bytes::new())
        .build();
    let rtx = Arc::new(ResolvedTransaction {
        transaction,
        resolved_cell_deps: Vec::new(),
        resolved_inputs: vec![
            CellMetaBuilder::from_cell_output(
                CellOutput::new_builder().capacity(input_capacity).build(),
                Bytes::new(),
            )
            .build(),
        ],
        resolved_dep_groups: Vec::new(),
    });
    let consensus = Arc::new(ConsensusBuilder::default().build());
    let tx_env = Arc::new(TxVerifyEnv::new_commit(
        &HeaderView::new_advanced_builder().build(),
    ));
    ContextualTransactionVerifier::new_with_cached_script_cycles(
        rtx,
        consensus,
        ContextualTestDataLoader,
        tx_env,
        Some(cached_script_cycles),
    )
}

#[test]
fn test_cached_script_cycles_do_not_skip_capacity_verification() {
    let verifier = contextual_verifier_with_cached_script_cycles(
        capacity_bytes!(149),
        capacity_bytes!(150),
        42,
    );

    assert_error_eq!(
        verifier.verify(u64::MAX, false).unwrap_err(),
        TransactionError::OutputsSumOverflow {
            inputs_sum: capacity_bytes!(149),
            outputs_sum: capacity_bytes!(150),
        },
    );
}

#[test]
fn test_cached_script_cycles_recalculate_fee() {
    let verifier = contextual_verifier_with_cached_script_cycles(
        capacity_bytes!(200),
        capacity_bytes!(150),
        42,
    );

    assert_eq!(
        verifier.verify(u64::MAX, false).unwrap(),
        Completed {
            cycles: 42,
            fee: capacity_bytes!(50),
        },
    );
}

#[test]
fn test_cached_script_cycles_respect_max_cycles() {
    let verifier = contextual_verifier_with_cached_script_cycles(
        capacity_bytes!(200),
        capacity_bytes!(150),
        42,
    );

    assert_error_eq!(
        verifier.verify(41, false).unwrap_err(),
        ScriptError::ExceededMaximumCycles(41).unknown_source(),
    );
}

#[test]
pub fn test_duplicate_cell_deps() {
    let out_point = OutPoint::new(h256!("0x1").into(), 0);
    let cell_dep = CellDep::new_builder().out_point(out_point).build();
    let transaction = TransactionBuilder::default()
        .cell_deps(vec![cell_dep.clone(), cell_dep.clone()])
        .build();

    let verifier = DuplicateDepsVerifier::new(&transaction);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::DuplicateCellDeps {
            out_point: cell_dep.out_point()
        },
    );
}

#[test]
pub fn test_duplicate_header_deps() {
    let transaction = TransactionBuilder::default()
        .header_deps(vec![h256!("0x1").into(), h256!("0x1").into()])
        .build();

    let verifier = DuplicateDepsVerifier::new(&transaction);

    assert_error_eq!(
        verifier.verify().unwrap_err(),
        TransactionError::DuplicateHeaderDeps {
            hash: h256!("0x1").into()
        },
    );
}

#[test]
fn ordinary_outputs_cannot_use_reward_exception() {
    let lock = Script::new_builder()
        .code_hash(kryvon_crypto::transaction::SQISIGN_LOCK_CODE_HASH)
        .args([0x42; 32])
        .build();
    for amount in [0, 1, 729_999_999, 730_000_000] {
        let output = CellOutput::new_builder()
            .capacity(Capacity::shannons(amount))
            .lock(lock.clone())
            .build();
        let tx = TransactionBuilder::default()
            .input(CellInput::new(OutPoint::new([1; 32].pack(), 0), 0))
            .output(output)
            .output_data(Bytes::new())
            .build();
        let inputs = vec![
            CellMetaBuilder::from_cell_output(
                CellOutput::new_builder()
                    .capacity(Capacity::shannons(8_500_000_000))
                    .lock(lock.clone())
                    .build(),
                Bytes::new(),
            )
            .build(),
        ];
        let resolved = Arc::new(ResolvedTransaction {
            transaction: tx,
            resolved_inputs: inputs,
            resolved_cell_deps: vec![],
            resolved_dep_groups: vec![],
        });
        assert_eq!(
            CapacityVerifier::new(resolved)
                .verify()
                .is_ok(),
            amount >= 730_000_000
        );
    }
}

#[test]
fn subminimum_rewards_consolidate_only_at_four_epoch_maturity() {
    let lock = Script::new_builder()
        .code_hash(kryvon_crypto::transaction::SQISIGN_LOCK_CODE_HASH)
        .args([0x42; 32])
        .build();
    let earned = EpochNumberWithFraction::new(10, 5, 10);
    let inputs: Vec<_> = (0..2)
        .map(|index| {
            CellMetaBuilder::from_cell_output(
                CellOutput::new_builder()
                    .capacity(Capacity::shannons(531_250_000))
                    .lock(lock.clone())
                    .build(),
                Bytes::new(),
            )
            .out_point(OutPoint::new([index + 1; 32].pack(), 0))
            .transaction_info(TransactionInfo::new(
                30 + u64::from(index),
                earned,
                Byte32::default(),
                0,
            ))
            .build()
        })
        .collect();
    let tx = TransactionBuilder::default()
        .inputs(
            inputs
                .iter()
                .map(|cell| CellInput::new(cell.out_point.clone(), 0))
                .collect::<Vec<_>>(),
        )
        .output(
            CellOutput::new_builder()
                .capacity(Capacity::shannons(1_061_500_000))
                .lock(lock)
                .build(),
        )
        .output_data(Bytes::new())
        .build();
    let resolved = Arc::new(ResolvedTransaction {
        transaction: tx,
        resolved_inputs: inputs,
        resolved_cell_deps: vec![],
        resolved_dep_groups: vec![],
    });
    assert!(
        CapacityVerifier::new(Arc::clone(&resolved))
            .verify()
            .is_ok()
    );
    assert_eq!(
        resolved.inputs_capacity().unwrap().as_u64()
            - resolved.outputs_capacity().unwrap().as_u64(),
        1_000_000
    );
    for (epoch, valid) in [
        (EpochNumberWithFraction::new(14, 4, 10), false),
        (EpochNumberWithFraction::new(14, 5, 10), true),
    ] {
        assert_eq!(
            MaturityVerifier::new(
                Arc::clone(&resolved),
                epoch,
                EpochNumberWithFraction::new(4, 0, 1)
            )
            .verify()
            .is_ok(),
            valid
        );
    }
}
