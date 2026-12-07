use crate::uncles_verifier::{UncleProvider, UnclesVerifier};
use kryvon_async_runtime::Handle;
use kryvon_chain_spec::consensus::{Consensus, ConsensusProvider};
use kryvon_error::{Error, InternalErrorKind};
use kryvon_logger::error_target;
use kryvon_merkle_mountain_range::MMRStore;
use kryvon_reward_calculator::RewardCalculator;
use kryvon_store::{ChainStore, data_loader_wrapper::AsDataLoader};
use kryvon_traits::HeaderProvider;
use kryvon_types::{
    core::error::OutPointError,
    core::{
        BlockReward, BlockView, Capacity, Cycle, EpochExt, HeaderView, TransactionView,
        cell::{HeaderChecker, ResolvedTransaction},
    },
    packed::{Byte32, HeaderDigest, Script},
    prelude::*,
    utilities::merkle_mountain_range::ChainRootMMR,
};
use kryvon_verification::cache::{
    CachedScriptCycles, Completed, FetchedTxVerificationCache, TxVerificationCache,
    TxVerificationCacheLookup, VerifyCacheKey,
};
use kryvon_verification::{
    BlockErrorKind, CellbaseError, CommitError, ContextualTransactionVerifier, UnknownParentError,
};
use kryvon_verification::{BlockTransactionsError, EpochError, TxVerifyEnv};
use kryvon_verification_traits::Switch;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::{RwLock, oneshot};

/// Context for context-dependent block verification
pub struct VerifyContext<CS> {
    pub(crate) store: Arc<CS>,
    pub(crate) consensus: Arc<Consensus>,
}

impl<CS> Clone for VerifyContext<CS> {
    fn clone(&self) -> Self {
        VerifyContext {
            store: Arc::clone(&self.store),
            consensus: Arc::clone(&self.consensus),
        }
    }
}

impl<CS: ChainStore> VerifyContext<CS> {
    /// Create new VerifyContext from `Store` and `Consensus`
    pub fn new(store: Arc<CS>, consensus: Arc<Consensus>) -> Self {
        VerifyContext { store, consensus }
    }

    fn finalize_block_reward(&self, parent: &HeaderView) -> Result<(Script, BlockReward), Error> {
        RewardCalculator::new(&self.consensus, self.store.as_ref())
            .block_reward_to_finalize(parent)
            .map_err(|e| Error::from(InternalErrorKind::CapacityOverflow.other(e)))
    }
}

impl<CS: ChainStore> HeaderProvider for VerifyContext<CS> {
    fn get_header(&self, hash: &Byte32) -> Option<HeaderView> {
        self.store.get_block_header(hash)
    }
}

impl<CS: ChainStore> HeaderChecker for VerifyContext<CS> {
    fn check_valid(&self, block_hash: &Byte32) -> Result<(), OutPointError> {
        if !self.store.is_main_chain(block_hash) {
            return Err(OutPointError::InvalidHeader(block_hash.clone()));
        }
        self.store
            .get_block_header(block_hash)
            .ok_or_else(|| OutPointError::InvalidHeader(block_hash.clone()))?;
        Ok(())
    }
}

impl<CS: ChainStore> ConsensusProvider for VerifyContext<CS> {
    fn get_consensus(&self) -> &Consensus {
        &self.consensus
    }
}

pub struct UncleVerifierContext<'a, 'b, CS> {
    epoch: &'b EpochExt,
    context: &'a VerifyContext<CS>,
}

impl<'a, 'b, CS: ChainStore> UncleVerifierContext<'a, 'b, CS> {
    pub(crate) fn new(context: &'a VerifyContext<CS>, epoch: &'b EpochExt) -> Self {
        UncleVerifierContext { epoch, context }
    }
}

impl<'a, 'b, CS: ChainStore> UncleProvider for UncleVerifierContext<'a, 'b, CS> {
    fn double_inclusion(&self, hash: &Byte32) -> bool {
        self.context.store.get_block_number(hash).is_some() || self.context.store.is_uncle(hash)
    }

    fn descendant(&self, uncle: &HeaderView) -> bool {
        let parent_hash = uncle.data().raw().parent_hash();
        let uncle_number = uncle.number();
        let store = &self.context.store;

        if store.get_block_number(&parent_hash).is_some() {
            return store
                .get_block_header(&parent_hash)
                .map(|parent| (parent.number() + 1) == uncle_number)
                .unwrap_or(false);
        }

        if let Some(uncle_parent) = store.get_uncle_header(&parent_hash) {
            return (uncle_parent.number() + 1) == uncle_number;
        }

        false
    }

    fn uncle_ancestor(&self, hash: &Byte32) -> Option<HeaderView> {
        let store = &self.context.store;
        store
            .get_block_header(hash)
            .or_else(|| store.get_uncle_header(hash))
    }

    fn epoch(&self) -> &EpochExt {
        self.epoch
    }

    fn consensus(&self) -> &Consensus {
        &self.context.consensus
    }
}

pub struct TwoPhaseCommitVerifier<'a, CS> {
    context: &'a VerifyContext<CS>,
    block: &'a BlockView,
}

impl<'a, CS: ChainStore> TwoPhaseCommitVerifier<'a, CS> {
    pub fn new(context: &'a VerifyContext<CS>, block: &'a BlockView) -> Self {
        TwoPhaseCommitVerifier { context, block }
    }

    pub fn verify(&self) -> Result<(), Error> {
        if self.block.is_genesis() {
            return Ok(());
        }
        let block_number = self.block.header().number();
        let proposal_window = self.context.consensus.tx_proposal_window();
        let proposal_start = block_number.saturating_sub(proposal_window.farthest());
        let mut proposal_end = block_number.saturating_sub(proposal_window.closest());

        let mut block_hash = self
            .context
            .store
            .get_block_hash(proposal_end)
            .ok_or(CommitError::AncestorNotFound)?;

        let mut proposal_txs_ids = HashSet::new();

        while proposal_end >= proposal_start {
            let header = self
                .context
                .store
                .get_block_header(&block_hash)
                .ok_or(CommitError::AncestorNotFound)?;
            if header.is_genesis() {
                break;
            }

            if let Some(ids) = self.context.store.get_block_proposal_txs_ids(&block_hash) {
                proposal_txs_ids.extend(ids);
            }
            if let Some(uncles) = self.context.store.get_block_uncles(&block_hash) {
                uncles
                    .data()
                    .into_iter()
                    .for_each(|uncle| proposal_txs_ids.extend(uncle.proposals()));
            }

            block_hash = header.data().raw().parent_hash();
            proposal_end -= 1;
        }

        let committed_ids: HashSet<_> = self
            .block
            .transactions()
            .iter()
            .skip(1)
            .map(TransactionView::proposal_short_id)
            .collect();

        if committed_ids.difference(&proposal_txs_ids).next().is_some() {
            error_target!(
                crate::LOG_TARGET,
                "BlockView {} {}",
                self.block.number(),
                self.block.hash()
            );
            error_target!(crate::LOG_TARGET, "proposal_window {:?}", proposal_window);
            error_target!(crate::LOG_TARGET, "Committed Ids:");
            for committed_id in committed_ids.iter() {
                error_target!(crate::LOG_TARGET, "    {:?}", committed_id);
            }
            error_target!(crate::LOG_TARGET, "Proposal Txs Ids:");
            for proposal_txs_id in proposal_txs_ids.iter() {
                error_target!(crate::LOG_TARGET, "    {:?}", proposal_txs_id);
            }
            return Err((CommitError::Invalid).into());
        }
        Ok(())
    }
}

pub struct RewardVerifier<'a, 'b, CS> {
    resolved: &'a [Arc<ResolvedTransaction>],
    parent: &'b HeaderView,
    context: &'a VerifyContext<CS>,
}

impl<'a, 'b, CS: ChainStore> RewardVerifier<'a, 'b, CS> {
    pub fn new(
        context: &'a VerifyContext<CS>,
        resolved: &'a [Arc<ResolvedTransaction>],
        parent: &'b HeaderView,
    ) -> Self {
        RewardVerifier {
            parent,
            context,
            resolved,
        }
    }

    pub fn verify(&self) -> Result<(), Error> {
        let number =
            self.parent.number().checked_add(1).ok_or_else(|| {
                InternalErrorKind::CapacityOverflow.other("Block number overflow")
            })?;
        let cellbase = self
            .resolved
            .first()
            .ok_or(CellbaseError::InvalidQuantity)?;
        let no_target = number <= self.context.consensus.finalization_delay_length();
        if no_target {
            return Self::verify_output(
                &cellbase.transaction,
                &Script::default(),
                Capacity::zero(),
                number,
            );
        }
        let (target_lock, block_reward) = self.context.finalize_block_reward(self.parent)?;
        Self::verify_output(
            &cellbase.transaction,
            &target_lock,
            block_reward.total,
            number,
        )
    }

    pub(crate) fn verify_output(
        cellbase: &TransactionView,
        target: &Script,
        due: Capacity,
        number: u64,
    ) -> Result<(), Error> {
        if number == 0
            || !cellbase.is_cellbase()
            || cellbase.inputs().get(0)
                != Some(kryvon_types::packed::CellInput::new_cellbase_input(number))
        {
            return Err(CellbaseError::InvalidInput.into());
        }
        let outputs = cellbase.outputs();
        let data = cellbase.outputs_data();
        if due == Capacity::zero() {
            return if outputs.is_empty() && data.is_empty() {
                Ok(())
            } else {
                Err(CellbaseError::InvalidRewardTarget.into())
            };
        }
        if outputs.len() != 1 || data.len() != 1 {
            return Err(CellbaseError::InvalidOutputQuantity.into());
        }
        let output = outputs.get(0).expect("one output");
        if !data.get(0).expect("one data entry").is_empty() {
            return Err(CellbaseError::InvalidOutputData.into());
        }
        kryvon_crypto::transaction::validate_payment_output(&output)
            .map_err(|_| Error::from(CellbaseError::InvalidOutputLock))?;
        if output.lock() != *target {
            return Err(CellbaseError::InvalidRewardTarget.into());
        }
        if Capacity::from(output.capacity()) != due {
            return Err(CellbaseError::InvalidRewardAmount.into());
        }
        Ok(())
    }
}

struct BlockTxsVerifier<'a, CS> {
    context: VerifyContext<CS>,
    header: HeaderView,
    handle: &'a Handle,
    txs_verify_cache: &'a Arc<RwLock<TxVerificationCache>>,
}

impl<'a, CS: ChainStore + 'static> BlockTxsVerifier<'a, CS> {
    pub fn new(
        context: VerifyContext<CS>,
        header: HeaderView,
        handle: &'a Handle,
        txs_verify_cache: &'a Arc<RwLock<TxVerificationCache>>,
    ) -> Self {
        BlockTxsVerifier {
            context,
            header,
            handle,
            txs_verify_cache,
        }
    }

    fn fetched_cache(&self, rtxs: &'a [Arc<ResolvedTransaction>]) -> FetchedTxVerificationCache {
        let (sender, receiver) = oneshot::channel();
        let txs_verify_cache = Arc::clone(self.txs_verify_cache);
        let keys: Vec<VerifyCacheKey> = rtxs
            .iter()
            .skip(1)
            .map(|rtx| VerifyCacheKey::from(&rtx.transaction))
            .collect();
        self.handle.spawn(async move {
            let guard = txs_verify_cache.read().await;
            let ret = keys
                .into_iter()
                .filter_map(|key| {
                    guard
                        .get_by_wtx_hash(&key)
                        .cloned()
                        .map(|value| (key, value))
                })
                .collect();

            if let Err(e) = sender.send(ret) {
                error_target!(crate::LOG_TARGET, "TxsVerifier fetched_cache error {:?}", e);
            };
        });
        self.handle
            .block_on(receiver)
            .expect("fetched cache no exception")
    }

    fn update_cache(&self, entries: Vec<(VerifyCacheKey, CachedScriptCycles)>) {
        let txs_verify_cache = Arc::clone(self.txs_verify_cache);
        self.handle.spawn(async move {
            let mut guard = txs_verify_cache.write().await;
            for (key, cached_cycles) in entries {
                guard.put(key, cached_cycles);
            }
        });
    }

    pub fn verify(
        &self,
        resolved: &'a [Arc<ResolvedTransaction>],
        skip_script_verify: bool,
    ) -> Result<(Cycle, Vec<Completed>), Error> {
        // Skip the cache entirely when scripts are not verified, and omit the
        // cellbase transaction because its entry would never be reused.
        let fetched_cache = if !skip_script_verify && resolved.len() > 1 {
            self.fetched_cache(resolved)
        } else {
            FetchedTxVerificationCache::new()
        };

        let tx_env = Arc::new(TxVerifyEnv::new_commit(&self.header));

        // make verifiers orthogonal
        let ret = resolved
            .par_iter()
            .enumerate()
            .map(|(index, tx)| {
                let key = VerifyCacheKey::from(&tx.transaction);
                let cached_script_cycles = fetched_cache
                    .get_by_wtx_hash(&key)
                    .map(|entry| entry.cycles);

                ContextualTransactionVerifier::new_with_cached_script_cycles(
                    Arc::clone(tx),
                    Arc::clone(&self.context.consensus),
                    self.context.store.as_data_loader(),
                    Arc::clone(&tx_env),
                    cached_script_cycles,
                )
                .verify(
                    self.context.consensus.max_block_cycles(),
                    skip_script_verify,
                )
                .map_err(|error| {
                    BlockTransactionsError {
                        index: index as u32,
                        error,
                    }
                    .into()
                })
                .map(|completed| (key, completed))

            })
            .skip(1) // skip cellbase tx
            .collect::<Result<Vec<(VerifyCacheKey, Completed)>, Error>>()?;

        let sum: Cycle = ret.iter().map(|(_, cache_entry)| cache_entry.cycles).sum();
        let cache_entires = ret
            .iter()
            .map(|(_, completed)| completed)
            .cloned()
            .collect();
        if !skip_script_verify && !ret.is_empty() {
            self.update_cache(
                ret.iter()
                    .map(|(key, completed)| {
                        (key.clone(), CachedScriptCycles::new(completed.cycles))
                    })
                    .collect(),
            );
        }

        if sum > self.context.consensus.max_block_cycles() {
            Err(BlockErrorKind::ExceededMaximumCycles.into())
        } else {
            Ok((sum, cache_entires))
        }
    }
}
/// EpochVerifier
///
/// Check for block epoch
pub struct EpochVerifier<'a> {
    epoch: &'a EpochExt,
    block: &'a BlockView,
}

impl<'a> EpochVerifier<'a> {
    pub fn new(epoch: &'a EpochExt, block: &'a BlockView) -> Self {
        EpochVerifier { epoch, block }
    }

    #[cfg(test)]
    pub fn verify(&self) -> Result<(), Error> {
        self.verify_with_target(self.epoch.compact_target())
    }

    fn verify_with_target(&self, expected: u32) -> Result<(), Error> {
        let header = self.block.header();
        let actual_epoch_with_fraction = header.epoch();
        let block_number = header.number();
        let epoch_with_fraction = self.epoch.number_with_fraction(block_number);
        if actual_epoch_with_fraction != epoch_with_fraction {
            return Err(EpochError::NumberMismatch {
                expected: epoch_with_fraction.full_value(),
                actual: actual_epoch_with_fraction.full_value(),
            }
            .into());
        }
        let actual_compact_target = header.compact_target();
        if expected != actual_compact_target {
            return Err(EpochError::TargetMismatch {
                expected,
                actual: actual_compact_target,
            }
            .into());
        }
        Ok(())
    }
}

/// BlockExtensionVerifier.
///
/// Check block extension.
#[derive(Clone)]
pub struct BlockExtensionVerifier<'a, MS> {
    chain_root_mmr: &'a ChainRootMMR<MS>,
}

impl<'a, MS: MMRStore<HeaderDigest>> BlockExtensionVerifier<'a, MS> {
    pub fn new(chain_root_mmr: &'a ChainRootMMR<MS>) -> Self {
        BlockExtensionVerifier { chain_root_mmr }
    }

    pub fn verify(&self, block: &BlockView) -> Result<(), Error> {
        let extra_fields_count = block.data().count_extra_fields();

        match extra_fields_count {
            0 => {
                return Err(BlockErrorKind::NoBlockExtension.into());
            }
            1 => {
                let extension = if let Some(data) = block.extension() {
                    data
                } else {
                    return Err(BlockErrorKind::UnknownFields.into());
                };
                if extension.is_empty() {
                    return Err(BlockErrorKind::EmptyBlockExtension.into());
                }
                if extension.len() > 96 {
                    return Err(BlockErrorKind::ExceededMaximumBlockExtensionBytes.into());
                }
                {
                    if extension.len() < 32 {
                        return Err(BlockErrorKind::InvalidBlockExtension.into());
                    }

                    let chain_root = self
                        .chain_root_mmr
                        .get_root()
                        .map_err(|e| InternalErrorKind::MMR.other(e))?;
                    let actual_root_hash = chain_root.calc_mmr_hash();
                    let expected_root_hash =
                        Byte32::new_unchecked(extension.raw_data().slice(..32));
                    if actual_root_hash != expected_root_hash {
                        return Err(BlockErrorKind::InvalidChainRoot.into());
                    }
                }
            }
            _ => {
                return Err(BlockErrorKind::UnknownFields.into());
            }
        }

        let actual_extra_hash = block.calc_extra_hash().extra_hash();
        if actual_extra_hash != block.extra_hash() {
            return Err(BlockErrorKind::InvalidExtraHash.into());
        }
        Ok(())
    }
}

/// Context-dependent verification checks for block
///
/// Contains:
/// - [`EpochVerifier`](./struct.EpochVerifier.html)
/// - [`UnclesVerifier`](./struct.UnclesVerifier.html)
/// - [`TwoPhaseCommitVerifier`](./struct.TwoPhaseCommitVerifier.html)
/// - [`RewardVerifier`](./struct.RewardVerifier.html)
/// - [`BlockTxsVerifier`](./struct.BlockTxsVerifier.html)
pub struct ContextualBlockVerifier<'a, CS, MS> {
    context: VerifyContext<CS>,
    switch: Switch,
    handle: &'a Handle,
    txs_verify_cache: Arc<RwLock<TxVerificationCache>>,
    chain_root_mmr: &'a ChainRootMMR<MS>,
}

impl<'a, CS: ChainStore + 'static, MS: MMRStore<HeaderDigest>> ContextualBlockVerifier<'a, CS, MS> {
    /// Create new ContextualBlockVerifier
    pub fn new(
        context: VerifyContext<CS>,
        handle: &'a Handle,
        switch: Switch,
        txs_verify_cache: Arc<RwLock<TxVerificationCache>>,
        chain_root_mmr: &'a ChainRootMMR<MS>,
    ) -> Self {
        ContextualBlockVerifier {
            context,
            handle,
            switch,
            txs_verify_cache,
            chain_root_mmr,
        }
    }

    /// Perform context-dependent verification checks for block
    pub fn verify(
        &'a self,
        resolved: &'a [Arc<ResolvedTransaction>],
        block: &'a BlockView,
    ) -> Result<(Cycle, Vec<Completed>), Error> {
        let parent_hash = block.data().header().raw().parent_hash();
        let header = block.header();
        let parent = self
            .context
            .store
            .get_block_header(&parent_hash)
            .ok_or_else(|| UnknownParentError {
                parent_hash: parent_hash.clone(),
            })?;

        let epoch_ext = if block.is_genesis() {
            self.context.consensus.genesis_epoch_ext().to_owned()
        } else {
            self.context
                .consensus
                .next_epoch_ext(&parent, &self.context.store.borrow_as_data_loader())
                .ok_or_else(|| UnknownParentError {
                    parent_hash: parent.hash(),
                })?
                .epoch()
        };

        if !self.switch.disable_epoch() {
            let expected = self.context.consensus.block_compact_target(
                block.number(),
                header.timestamp(),
                epoch_ext.compact_target(),
            );
            EpochVerifier::new(&epoch_ext, block).verify_with_target(expected)?;
        }

        if !self.switch.disable_uncles() {
            let uncle_verifier_context = UncleVerifierContext::new(&self.context, &epoch_ext);
            UnclesVerifier::new(uncle_verifier_context, block).verify()?;
        }

        if !self.switch.disable_two_phase_commit() {
            TwoPhaseCommitVerifier::new(&self.context, block).verify()?;
        }

        if !self.switch.disable_reward() {
            RewardVerifier::new(&self.context, resolved, &parent).verify()?;
        }

        if !self.switch.disable_extension() {
            BlockExtensionVerifier::new(self.chain_root_mmr).verify(block)?;
        }

        let ret = BlockTxsVerifier::new(
            self.context.clone(),
            header,
            self.handle,
            &self.txs_verify_cache,
        )
        .verify(resolved, self.switch.disable_script())?;
        Ok(ret)
    }
}
