use kryvon_chain_spec::consensus::{Asert, Consensus};
use kryvon_error::Error;
use kryvon_traits::{HeaderFields, HeaderFieldsProvider};
use kryvon_types::{
    core::{BlockView, EpochExt, HeaderView},
    packed::Byte32,
};
use kryvon_verification::{PowError, TimestampVerifier, UnclesError};
use std::collections::{HashMap, HashSet};

pub trait UncleProvider {
    fn double_inclusion(&self, hash: &Byte32) -> bool;

    fn consensus(&self) -> &Consensus;

    fn epoch(&self) -> &EpochExt;

    fn descendant(&self, uncle: &HeaderView) -> bool;

    fn uncle_ancestor(&self, hash: &Byte32) -> Option<HeaderView>;
}

struct UncleHeaderFields<'a, P> {
    provider: &'a P,
    embedded: &'a HashMap<Byte32, HeaderView>,
}

impl<P: UncleProvider> HeaderFieldsProvider for UncleHeaderFields<'_, P> {
    fn get_header_fields(&self, hash: &Byte32) -> Option<HeaderFields> {
        self.embedded
            .get(hash)
            .cloned()
            .or_else(|| self.provider.uncle_ancestor(hash))
            .map(Into::into)
    }
}

#[derive(Clone)]
pub struct UnclesVerifier<'a, P> {
    provider: P,
    block: &'a BlockView,
}

// A block B1 is considered to be the uncle of another block B2 if all of the following conditions are met:
// (1) they are in the same epoch and the uncle has the target required at its height;
// (2) height(B2) > height(B1);
// (3) B1's parent is either B2's ancestor or embedded in B2 or its ancestors as an uncle;
// and (4) B2 is the first block in its chain to refer to B1.
impl<'a, P> UnclesVerifier<'a, P>
where
    P: UncleProvider,
{
    pub fn new(provider: P, block: &'a BlockView) -> Self {
        UnclesVerifier { provider, block }
    }

    // -  uncles_num
    // -  depth
    // -  uncle not in main chain
    // -  uncle duplicate
    pub fn verify(&self) -> Result<(), Error> {
        let uncles_count = self.block.data().uncles().len() as u32;

        // if self.block.uncles is empty, return
        if uncles_count == 0 {
            return Ok(());
        }

        // if block is genesis, which is expected with zero uncles, return error
        if self.block.is_genesis() {
            return Err(UnclesError::OverCount {
                max: 0,
                actual: uncles_count,
            }
            .into());
        }

        // verify uncles length =< max_uncles_num
        let max_uncles_num = self.provider.consensus().max_uncles_num() as u32;
        if uncles_count > max_uncles_num {
            return Err(UnclesError::OverCount {
                max: max_uncles_num,
                actual: uncles_count,
            }
            .into());
        }

        let mut included = HashMap::<Byte32, HeaderView>::default();
        for uncle in self.block.uncles().into_iter() {
            let header = uncle.header();
            let expected = self.provider.consensus().block_compact_target(
                uncle.number(),
                header.timestamp(),
                self.provider.epoch().compact_target(),
            );
            if uncle.compact_target() != expected {
                return Err(UnclesError::InvalidTarget.into());
            }

            if self.provider.epoch().number() != uncle.epoch().number() {
                return Err((UnclesError::InvalidDifficultyEpoch).into());
            }

            if uncle.number() >= self.block.number() {
                return Err((UnclesError::InvalidNumber).into());
            }

            let embedded_descendant = included
                .get(&uncle.data().header().raw().parent_hash())
                .map(|parent| parent.number().checked_add(1) == Some(uncle.number()))
                .unwrap_or(false);

            if !(embedded_descendant || self.provider.descendant(&header)) {
                return Err((UnclesError::DescendantLimit).into());
            }

            if self.provider.consensus().asert_at(uncle.number()).is_some() {
                let headers = UncleHeaderFields {
                    provider: &self.provider,
                    embedded: &included,
                };
                TimestampVerifier::new(&headers, &header, Asert::MEDIAN_TIME_BLOCK_COUNT)
                    .verify_with_future_limit(Asert::ALLOWED_FUTURE_BLOCKTIME)?;
            }

            if included.contains_key(&uncle.hash()) {
                return Err((UnclesError::Duplicate(uncle.hash())).into());
            }

            if self.provider.double_inclusion(&uncle.hash()) {
                return Err((UnclesError::DoubleInclusion(uncle.hash())).into());
            }

            if uncle.data().proposals().len()
                > self.provider.consensus().max_block_proposals_limit() as usize
            {
                return Err((UnclesError::ExceededMaximumProposalsLimit).into());
            }

            if uncle.proposals_hash() != uncle.data().as_reader().calc_proposals_hash() {
                return Err((UnclesError::ProposalsHash).into());
            }

            let mut seen = HashSet::with_capacity(uncle.data().proposals().len());
            if !uncle
                .data()
                .proposals()
                .into_iter()
                .all(|id| seen.insert(id))
            {
                return Err((UnclesError::ProposalDuplicate).into());
            }

            if !self
                .provider
                .consensus()
                .pow_engine()
                .verify(&uncle.data().header())
            {
                return Err((PowError::InvalidNonce).into());
            }

            included.insert(uncle.hash(), header);
        }

        Ok(())
    }
}
