use super::*;

#[async_trait]
impl ChainRpc for ChainRpcImpl {
    fn get_block(
        &self,
        block_hash: H256,
        verbosity: Option<Uint32>,
        with_cycles: Option<bool>,
    ) -> Result<Option<BlockResponse>> {
        let snapshot = self.shared.snapshot();
        let block_hash = block_hash.into();

        self.get_block_by_hash(&snapshot, &block_hash, verbosity, with_cycles)
    }

    fn get_block_by_number(
        &self,
        block_number: BlockNumber,
        verbosity: Option<Uint32>,
        with_cycles: Option<bool>,
    ) -> Result<Option<BlockResponse>> {
        let snapshot = self.shared.snapshot();
        let block_hash = match snapshot.get_block_hash(block_number.into()) {
            Some(block_hash) => block_hash,
            None => return Ok(None),
        };

        let ret = self.get_block_by_hash(&snapshot, &block_hash, verbosity, with_cycles);
        if ret == Ok(None) {
            let message = format!(
                "Chain Index says block #{block_number} is {block_hash:#x}, but that block is not in the database"
            );
            error!("{message}");
            return Err(RPCError::custom(
                RPCError::ChainIndexIsInconsistent,
                message,
            ));
        }
        ret
    }

    fn get_header(
        &self,
        block_hash: H256,
        verbosity: Option<Uint32>,
    ) -> Result<Option<ResponseFormat<HeaderView>>> {
        let snapshot = self.shared.snapshot();
        let block_hash = block_hash.into();
        if !snapshot.is_main_chain(&block_hash) {
            return Ok(None);
        }

        let verbosity = verbosity
            .map(|v| v.value())
            .unwrap_or(DEFAULT_HEADER_VERBOSITY_LEVEL);
        if verbosity == 1 {
            Ok(snapshot
                .get_block_header(&block_hash)
                .map(|header| ResponseFormat::json(header.into())))
        } else if verbosity == 0 {
            Ok(snapshot
                .get_packed_block_header(&block_hash)
                .map(|packed| ResponseFormat::hex(packed.as_bytes())))
        } else {
            Err(RPCError::invalid_params("invalid verbosity level"))
        }
    }

    fn get_header_by_number(
        &self,
        block_number: BlockNumber,
        verbosity: Option<Uint32>,
    ) -> Result<Option<ResponseFormat<HeaderView>>> {
        let snapshot = self.shared.snapshot();
        let block_hash = match snapshot.get_block_hash(block_number.into()) {
            Some(block_hash) => block_hash,
            None => return Ok(None),
        };

        let verbosity = verbosity
            .map(|v| v.value())
            .unwrap_or(DEFAULT_HEADER_VERBOSITY_LEVEL);
        let result = if verbosity == 1 {
            snapshot
                .get_block_header(&block_hash)
                .map(|header| Some(ResponseFormat::json(header.into())))
        } else if verbosity == 0 {
            snapshot
                .get_packed_block_header(&block_hash)
                .map(|header| Some(ResponseFormat::hex(header.as_bytes())))
        } else {
            return Err(RPCError::invalid_params("invalid verbosity level"));
        };

        result.ok_or_else(|| {
            let message = format!(
                "Chain Index says block #{block_number} is {block_hash:#x}, but that block is not in the database"
            );
            error!("{message}");
            RPCError::custom(RPCError::ChainIndexIsInconsistent, message)
        })
    }

    fn get_block_filter(&self, block_hash: H256) -> Result<Option<BlockFilter>> {
        let store = self.shared.store();
        let block_hash = block_hash.into();
        if !store.is_main_chain(&block_hash) {
            return Ok(None);
        }
        Ok(store.get_block_filter(&block_hash).map(|data| {
            let hash = store
                .get_block_filter_hash(&block_hash)
                .expect("stored filter hash");
            BlockFilter {
                data: data.into(),
                hash: hash.into(),
            }
        }))
    }

    fn get_transaction(
        &self,
        tx_hash: H256,
        verbosity: Option<Uint32>,
        only_committed: Option<bool>,
    ) -> Result<TransactionWithStatusResponse> {
        let tx_hash = tx_hash.into();
        let verbosity = verbosity
            .map(|v| v.value())
            .unwrap_or(DEFAULT_GET_TRANSACTION_VERBOSITY_LEVEL);

        let only_committed: bool = only_committed.unwrap_or(false);

        if verbosity == 0 {
            // when verbosity=0, it's response value is as same as verbosity=2, but it
            // return a 0x-prefixed hex encoded molecule packed::Transaction` on `transaction` field
            self.get_transaction_verbosity2(tx_hash, only_committed)
                .map(|tws| TransactionWithStatusResponse::from(tws, ResponseFormatInnerType::Hex))
        } else if verbosity == 1 {
            // The RPC does not return the transaction content and the field transaction must be null.
            self.get_transaction_verbosity1(tx_hash, only_committed)
                .map(|tws| TransactionWithStatusResponse::from(tws, ResponseFormatInnerType::Json))
        } else if verbosity == 2 {
            // if tx_status.status is pending, proposed, or committed,
            // the RPC returns the transaction content as field transaction,
            // otherwise the field is null.
            self.get_transaction_verbosity2(tx_hash, only_committed)
                .map(|tws| TransactionWithStatusResponse::from(tws, ResponseFormatInnerType::Json))
        } else {
            Err(RPCError::invalid_params("invalid verbosity level"))
        }
    }

    fn get_block_hash(&self, block_number: BlockNumber) -> Result<Option<H256>> {
        Ok(self
            .shared
            .snapshot()
            .get_block_hash(block_number.into())
            .map(|h| h.into()))
    }

    fn get_tip_header(&self, verbosity: Option<Uint32>) -> Result<ResponseFormat<HeaderView>> {
        let verbosity = verbosity
            .map(|v| v.value())
            .unwrap_or(DEFAULT_HEADER_VERBOSITY_LEVEL);
        if verbosity == 1 {
            Ok(ResponseFormat::json(
                self.shared.snapshot().tip_header().clone().into(),
            ))
        } else if verbosity == 0 {
            Ok(ResponseFormat::hex(
                self.shared.snapshot().tip_header().data().as_bytes(),
            ))
        } else {
            Err(RPCError::invalid_params("invalid verbosity level"))
        }
    }

    fn get_current_epoch(&self) -> Result<EpochView> {
        Ok(EpochView::from_ext(
            self.shared.snapshot().epoch_ext().into(),
        ))
    }

    fn get_epoch_by_number(&self, epoch_number: EpochNumber) -> Result<Option<EpochView>> {
        let snapshot = self.shared.snapshot();
        Ok(snapshot
            .get_epoch_index(epoch_number.into())
            .and_then(|hash| {
                snapshot
                    .get_epoch_ext(&hash)
                    .map(|ext| EpochView::from_ext(ext.into()))
            }))
    }

    fn get_live_cell(
        &self,
        out_point: OutPoint,
        with_data: bool,
        include_tx_pool: Option<bool>,
    ) -> Result<CellWithStatus> {
        let cell_status: CellStatus = if include_tx_pool.unwrap_or_default() {
            self.shared
                .tx_pool_controller()
                .get_live_cell(out_point.into(), with_data)
                .map_err(|err| RPCError::custom(RPCError::KRYVONInternalError, err.to_string()))?
        } else {
            self.shared
                .snapshot()
                .as_ref()
                .cell(&out_point.into(), with_data)
        };
        Ok(cell_status.into())
    }

    fn get_tip_block_number(&self) -> Result<BlockNumber> {
        Ok(self.shared.snapshot().tip_header().number().into())
    }

    fn get_block_economic_state(&self, block_hash: H256) -> Result<Option<BlockEconomicState>> {
        let snapshot = self.shared.snapshot();

        let block_number =
            if let Some(block_number) = snapshot.get_block_number(&(&block_hash).into()) {
                block_number
            } else {
                return Ok(None);
            };

        let delay_length = snapshot.consensus().finalization_delay_length();
        let finalized_at_number = block_number + delay_length;
        if block_number == 0 || snapshot.tip_number() < finalized_at_number {
            return Ok(None);
        }

        let block_hash = (&block_hash).into();
        let finalized_at = if let Some(block_hash) = snapshot.get_block_hash(finalized_at_number) {
            block_hash
        } else {
            return Ok(None);
        };

        let issuance = core::BlockIssuance {
            primary: kryvon_chain_spec::issuance::block_subsidy(block_number),
        };

        let txs_fee = if let Some(txs_fee) =
            snapshot.get_block_ext(&block_hash).and_then(|block_ext| {
                block_ext
                    .txs_fees
                    .iter()
                    .try_fold(core::Capacity::zero(), |acc, tx_fee| acc.safe_add(*tx_fee))
                    .ok()
            }) {
            txs_fee
        } else {
            return Ok(None);
        };

        Ok(snapshot.get_block_header(&block_hash).and_then(|header| {
            RewardCalculator::new(snapshot.consensus(), snapshot.as_ref())
                .block_reward_for_target(&header)
                .ok()
                .map(|(_, block_reward)| core::BlockEconomicState {
                    issuance,
                    miner_reward: block_reward.into(),
                    txs_fee,
                    finalized_at,
                })
                .map(Into::into)
        }))
    }

    fn get_transaction_proof(
        &self,
        tx_hashes: Vec<H256>,
        block_hash: Option<H256>,
    ) -> Result<TransactionProof> {
        let (block, leaf_indices) = self.get_tx_indices(tx_hashes, block_hash)?;
        Ok(TransactionProof {
            block_hash: block.hash().into(),
            witnesses_root: block.calc_witnesses_root().into(),
            proof: CBMT::build_merkle_proof(
                &block
                    .transactions()
                    .iter()
                    .map(|tx| tx.hash())
                    .collect::<Vec<_>>(),
                &leaf_indices,
            )
            .expect("build proof with verified inputs should be OK")
            .into(),
        })
    }

    fn verify_transaction_proof(&self, tx_proof: TransactionProof) -> Result<Vec<H256>> {
        let snapshot = self.shared.snapshot();

        snapshot
            .get_block(&(&tx_proof.block_hash).into())
            .ok_or_else(|| {
                RPCError::invalid_params(format!("Cannot find block {:#x}", tx_proof.block_hash))
            })
            .and_then(|block| {
                let witnesses_root = tx_proof.witnesses_root.into();
                let indices: Vec<u32> = tx_proof
                    .proof
                    .indices
                    .into_iter()
                    .map(|index| index.value())
                    .collect();

                // Reject empty, duplicate, or oversized indices.
                if indices.is_empty() || indices.len() > block.transactions().len() || {
                    let mut uniq = HashSet::new();
                    indices.iter().any(|idx| !uniq.insert(*idx))
                } {
                    return Err(RPCError::invalid_params(
                        "Invalid transaction proof indices",
                    ));
                }

                let merkle_proof = MerkleProof::new(
                    indices,
                    tx_proof
                        .proof
                        .lemmas
                        .into_iter()
                        .map(|lemma| lemma.into())
                        .collect(),
                );

                CBMT::retrieve_leaves(block.tx_hashes(), &merkle_proof)
                    .and_then(|tx_hashes| {
                        merkle_proof
                            .root(&tx_hashes)
                            .and_then(|raw_transactions_root| {
                                if block.transactions_root()
                                    == merkle_root(&[raw_transactions_root, witnesses_root])
                                {
                                    Some(tx_hashes.iter().map(|hash| hash.into()).collect())
                                } else {
                                    None
                                }
                            })
                    })
                    .ok_or_else(|| RPCError::invalid_params("Invalid transaction proof"))
            })
    }

    fn get_transaction_and_witness_proof(
        &self,
        tx_hashes: Vec<H256>,
        block_hash: Option<H256>,
    ) -> Result<TransactionAndWitnessProof> {
        let (block, leaf_indices) = self.get_tx_indices(tx_hashes, block_hash)?;
        Ok(TransactionAndWitnessProof {
            block_hash: block.hash().into(),
            transactions_proof: CBMT::build_merkle_proof(
                &block
                    .transactions()
                    .iter()
                    .map(|tx| tx.hash())
                    .collect::<Vec<_>>(),
                &leaf_indices,
            )
            .expect("build proof with verified inputs should be OK")
            .into(),
            witnesses_proof: CBMT::build_merkle_proof(block.tx_witness_hashes(), &leaf_indices)
                .expect("build proof with verified inputs should be OK")
                .into(),
        })
    }

    fn verify_transaction_and_witness_proof(
        &self,
        tx_proof: TransactionAndWitnessProof,
    ) -> Result<Vec<H256>> {
        let snapshot = self.shared.snapshot();
        snapshot
            .get_block(&(&tx_proof.block_hash).into())
            .ok_or_else(|| {
                RPCError::invalid_params(format!("Cannot find block {:#x}", tx_proof.block_hash))
            })
            .and_then(|block| {
                let tx_indices: Vec<u32> = tx_proof
                    .transactions_proof
                    .indices
                    .into_iter()
                    .map(|index| index.value())
                    .collect();
                let witness_indices: Vec<u32> = tx_proof
                    .witnesses_proof
                    .indices
                    .into_iter()
                    .map(|index| index.value())
                    .collect();

                // Reject empty, duplicate, or oversized transaction proof indices.
                if tx_indices.is_empty() || tx_indices.len() > block.transactions().len() || {
                    let mut uniq = HashSet::new();
                    tx_indices.iter().any(|idx| !uniq.insert(*idx))
                } {
                    return Err(RPCError::invalid_params(
                        "Invalid transaction proof indices",
                    ));
                }

                // Reject empty, duplicate, or oversized witness proof indices.
                if witness_indices.is_empty()
                    || witness_indices.len() > block.tx_witness_hashes().len()
                    || {
                        let mut uniq = HashSet::new();
                        witness_indices.iter().any(|idx| !uniq.insert(*idx))
                    }
                {
                    return Err(RPCError::invalid_params("Invalid witness proof indices"));
                }

                // After deduplication the two index sets must match.
                {
                    let tx_set: HashSet<u32> = tx_indices.iter().copied().collect();
                    let witness_set: HashSet<u32> = witness_indices.iter().copied().collect();
                    if tx_set != witness_set {
                        return Err(RPCError::invalid_params(
                            "Transaction proof indices do not match witness proof indices",
                        ));
                    }
                }

                let transactions_merkle_proof = MerkleProof::new(
                    tx_indices,
                    tx_proof
                        .transactions_proof
                        .lemmas
                        .into_iter()
                        .map(|lemma| lemma.into())
                        .collect(),
                );
                let witnesses_merkle_proof = MerkleProof::new(
                    witness_indices,
                    tx_proof
                        .witnesses_proof
                        .lemmas
                        .into_iter()
                        .map(|lemma| lemma.into())
                        .collect(),
                );

                CBMT::retrieve_leaves(block.tx_witness_hashes(), &witnesses_merkle_proof)
                    .and_then(|witnesses_hashes| witnesses_merkle_proof.root(&witnesses_hashes))
                    .and_then(|witnesses_proof_root| {
                        CBMT::retrieve_leaves(block.tx_hashes(), &transactions_merkle_proof)
                            .and_then(|tx_hashes| {
                                transactions_merkle_proof.root(&tx_hashes).and_then(
                                    |raw_transactions_root| {
                                        if block.transactions_root()
                                            == merkle_root(&[
                                                raw_transactions_root,
                                                witnesses_proof_root,
                                            ])
                                        {
                                            Some(tx_hashes.iter().map(|hash| hash.into()).collect())
                                        } else {
                                            None
                                        }
                                    },
                                )
                            })
                    })
                    .ok_or_else(|| {
                        RPCError::invalid_params("Invalid transaction_and_witness proof")
                    })
            })
    }

    fn get_fork_block(
        &self,
        block_hash: H256,
        verbosity: Option<Uint32>,
    ) -> Result<Option<ResponseFormat<BlockView>>> {
        let snapshot = self.shared.snapshot();
        let block_hash = block_hash.into();
        if snapshot.is_main_chain(&block_hash) {
            return Ok(None);
        }

        let verbosity = verbosity
            .map(|v| v.value())
            .unwrap_or(DEFAULT_BLOCK_VERBOSITY_LEVEL);
        // TODO: verbosity level == 1, output block only contains tx_hash in JSON format
        if verbosity == 2 {
            Ok(snapshot
                .get_block(&block_hash)
                .map(|block| ResponseFormat::json(block.into())))
        } else if verbosity == 0 {
            Ok(snapshot
                .get_packed_block(&block_hash)
                .map(|packed| ResponseFormat::hex(packed.as_bytes())))
        } else {
            Err(RPCError::invalid_params("invalid verbosity level"))
        }
    }

    fn get_consensus(&self) -> Result<Consensus> {
        let consensus = self.shared.consensus().clone();
        Ok(consensus.into())
    }

    fn get_block_median_time(&self, block_hash: H256) -> Result<Option<Timestamp>> {
        let block_hash = block_hash.into();
        let snapshot = self.shared.snapshot();
        if !snapshot.is_main_chain(&block_hash) {
            return Ok(None);
        }

        let median_time = snapshot.block_median_time(
            &block_hash,
            self.shared.consensus().median_time_block_count(),
        );
        Ok(Some(median_time.into()))
    }

    fn estimate_cycles(&self, tx: Transaction) -> Result<EstimateCycles> {
        let tx: packed::Transaction = tx.into();
        CyclesEstimator::new(&self.shared).run(tx)
    }

    fn get_fee_rate_statics(&self, target: Option<Uint64>) -> Result<Option<FeeRateStatistics>> {
        Ok(FeeRateCollector::new(self.shared.snapshot().as_ref())
            .statistics(target.map(Into::into)))
    }

    fn get_fee_rate_statistics(&self, target: Option<Uint64>) -> Result<Option<FeeRateStatistics>> {
        Ok(FeeRateCollector::new(self.shared.snapshot().as_ref())
            .statistics(target.map(Into::into)))
    }
}
