use super::*;

impl ChainRpcImpl {
    pub(super) fn get_transaction_verbosity1(
        &self,
        tx_hash: packed::Byte32,
        only_committed: bool,
    ) -> Result<TransactionWithStatus> {
        let snapshot = self.shared.snapshot();

        if let Some(tx_info) = snapshot.get_transaction_info(&tx_hash) {
            let cycles = if tx_info.is_cellbase() {
                None
            } else {
                snapshot
                    .get_block_ext(&tx_info.block_hash)
                    .and_then(|block_ext| {
                        block_ext
                            .cycles
                            .and_then(|v| v.get(tx_info.index.saturating_sub(1)).copied())
                    })
            };
            return Ok(TransactionWithStatus::with_committed(
                None,
                tx_info.block_number,
                tx_info.block_hash.into(),
                tx_info.index as u32,
                cycles,
                None,
            ));
        }

        if only_committed {
            return Ok(TransactionWithStatus::with_unknown());
        }

        let tx_pool = self.shared.tx_pool_controller();
        let tx_status = tx_pool.get_tx_status(tx_hash);
        if let Err(e) = tx_status {
            error!("Send get_tx_status request error {}", e);
            return Err(RPCError::kryvon_internal_error(e));
        };
        let tx_status = tx_status.unwrap();

        if let Err(e) = tx_status {
            error!("get_tx_status from db error {}", e);
            return Err(RPCError::kryvon_internal_error(e));
        };
        let (tx_status, cycles) = tx_status.unwrap();
        Ok(TransactionWithStatus::omit_transaction(tx_status, cycles))
    }

    pub(super) fn get_transaction_verbosity2(
        &self,
        tx_hash: packed::Byte32,
        only_committed: bool,
    ) -> Result<TransactionWithStatus> {
        let snapshot = self.shared.snapshot();
        if let Some((tx, tx_info)) = snapshot.get_transaction_with_info(&tx_hash) {
            let cycles = if tx_info.is_cellbase() {
                None
            } else {
                snapshot
                    .get_block_ext(&tx_info.block_hash)
                    .and_then(|block_ext| {
                        block_ext
                            .cycles
                            .and_then(|v| v.get(tx_info.index.saturating_sub(1)).copied())
                    })
            };

            return Ok(TransactionWithStatus::with_committed(
                Some(tx),
                tx_info.block_number,
                tx_info.block_hash.into(),
                tx_info.index as u32,
                cycles,
                None,
            ));
        }

        if only_committed {
            return Ok(TransactionWithStatus::with_unknown());
        }

        let tx_pool = self.shared.tx_pool_controller();
        let transaction_with_status = tx_pool.get_transaction_with_status(tx_hash);
        if let Err(e) = transaction_with_status {
            error!("Send get_transaction_with_status request error {}", e);
            return Err(RPCError::kryvon_internal_error(e));
        };
        let transaction_with_status = transaction_with_status.unwrap();

        if let Err(e) = transaction_with_status {
            error!("Get transaction_with_status from db error {}", e);
            return Err(RPCError::kryvon_internal_error(e));
        };
        let transaction_with_status = transaction_with_status.unwrap();
        Ok(transaction_with_status)
    }

    pub(super) fn get_block_by_hash(
        &self,
        snapshot: &Snapshot,
        block_hash: &packed::Byte32,
        verbosity: Option<Uint32>,
        with_cycles: Option<bool>,
    ) -> Result<Option<BlockResponse>> {
        if !snapshot.is_main_chain(block_hash) {
            return Ok(None);
        }

        let verbosity = verbosity
            .map(|v| v.value())
            .unwrap_or(DEFAULT_BLOCK_VERBOSITY_LEVEL);

        // default false
        let with_cycles = with_cycles.unwrap_or(false);

        // TODO: verbosity level == 1, output block only contains tx_hash in JSON format
        let block_view = if verbosity == 2 {
            snapshot
                .get_block(block_hash)
                .map(|block| ResponseFormat::json(block.into()))
        } else if verbosity == 0 {
            snapshot
                .get_packed_block(block_hash)
                .map(|packed| ResponseFormat::hex(packed.as_bytes()))
        } else {
            return Err(RPCError::invalid_params("invalid verbosity level"));
        };

        Ok(block_view.map(|block| {
            if with_cycles {
                let cycles = snapshot
                    .get_block_ext(block_hash)
                    .and_then(|ext| ext.cycles);

                BlockResponse::with_cycles(
                    block,
                    cycles.map(|c| c.into_iter().map(Into::into).collect()),
                )
            } else {
                BlockResponse::regular(block)
            }
        }))
    }

    pub(super) fn get_tx_indices(
        &self,
        tx_hashes: Vec<H256>,
        block_hash: Option<H256>,
    ) -> Result<(core::BlockView, Vec<u32>)> {
        if tx_hashes.is_empty() {
            return Err(RPCError::invalid_params("Empty transaction hashes"));
        }
        let snapshot = self.shared.snapshot();

        let mut retrieved_block_hash = None;
        let mut tx_indices = HashSet::new();
        for tx_hash in tx_hashes {
            match snapshot.get_transaction_info(&(&tx_hash).into()) {
                Some(tx_info) => {
                    if retrieved_block_hash.is_none() {
                        retrieved_block_hash = Some(tx_info.block_hash);
                    } else if Some(tx_info.block_hash) != retrieved_block_hash {
                        return Err(RPCError::invalid_params(
                            "Not all transactions found in retrieved block",
                        ));
                    }

                    if !tx_indices.insert(tx_info.index as u32) {
                        return Err(RPCError::invalid_params(format!(
                            "Duplicated tx_hash {tx_hash:#x}"
                        )));
                    }
                }
                None => {
                    return Err(RPCError::invalid_params(format!(
                        "Transaction {tx_hash:#x} not yet in block"
                    )));
                }
            }
        }

        let retrieved_block_hash = retrieved_block_hash.expect("checked len");
        if let Some(specified_block_hash) = block_hash
            && !retrieved_block_hash.eq(&specified_block_hash.into())
        {
            return Err(RPCError::invalid_params(
                "Not all transactions found in specified block",
            ));
        }

        snapshot
            .get_block(&retrieved_block_hash)
            .ok_or_else(|| {
                let message = format!(
                    "Chain TransactionInfo says block {retrieved_block_hash:#x} existing, but that block is not in the database"
                );
                error!("{}", message);
                RPCError::custom(RPCError::ChainIndexIsInconsistent, message)
            })
            .map(|block| {
                (block, tx_indices.into_iter().collect::<Vec<_>>())
            })
    }
}

// CyclesEstimator run given transaction, and return the result, including execution cycles.
pub(crate) struct CyclesEstimator<'a> {
    shared: &'a Shared,
}

impl<'a> CellProvider for CyclesEstimator<'a> {
    fn cell(&self, out_point: &packed::OutPoint, eager_load: bool) -> CellStatus {
        let snapshot = self.shared.snapshot();
        snapshot
            .get_cell(out_point)
            .map(|mut cell_meta| {
                if eager_load
                    && let Some((data, data_hash)) = snapshot.get_cell_data(out_point) {
                        cell_meta.mem_cell_data = Some(data);
                        cell_meta.mem_cell_data_hash = Some(data_hash);
                    }
                CellStatus::live_cell(cell_meta)
            })  // treat as live cell, regardless of live or dead
            .unwrap_or(CellStatus::Unknown)
    }
}

impl<'a> HeaderChecker for CyclesEstimator<'a> {
    fn check_valid(&self, block_hash: &packed::Byte32) -> std::result::Result<(), OutPointError> {
        self.shared.snapshot().check_valid(block_hash)
    }
}

impl<'a> CyclesEstimator<'a> {
    pub(crate) fn new(shared: &'a Shared) -> Self {
        Self { shared }
    }

    pub(crate) fn run(&self, tx: packed::Transaction) -> Result<EstimateCycles> {
        let snapshot = self.shared.cloned_snapshot();
        let consensus = snapshot.cloned_consensus();
        match resolve_transaction(tx.into_view(), &mut HashSet::new(), self, self) {
            Ok(resolved) => {
                let max_cycles = consensus.max_block_cycles;
                let tip_header = snapshot.tip_header();
                let tx_env = TxVerifyEnv::new_submit(tip_header);
                match ScriptVerifier::new(
                    Arc::new(resolved),
                    snapshot.as_data_loader(),
                    consensus,
                    Arc::new(tx_env),
                )
                .verify(max_cycles)
                {
                    Ok(cycles) => Ok(EstimateCycles {
                        cycles: cycles.into(),
                    }),
                    Err(err) => Err(RPCError::custom_with_error(
                        RPCError::TransactionFailedToVerify,
                        err,
                    )),
                }
            }
            Err(err) => Err(RPCError::custom_with_error(
                RPCError::TransactionFailedToResolve,
                err,
            )),
        }
    }
}
