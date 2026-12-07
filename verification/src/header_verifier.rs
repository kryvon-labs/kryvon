use crate::{
    ALLOWED_FUTURE_BLOCKTIME, EpochError, NumberError, PowError, TimestampError, UnknownParentError,
};
use kryvon_chain_spec::consensus::{Asert, Consensus};
use kryvon_error::Error;
use kryvon_pow::PowEngine;
use kryvon_systemtime::unix_time_as_millis;
use kryvon_traits::HeaderFieldsProvider;
use kryvon_types::core::{BlockNumber, EpochNumberWithFraction, HeaderView};
use kryvon_verification_traits::Verifier;

/// Context-dependent verification checks for block header
///
/// By "context", only mean the previous block headers here.
pub struct HeaderVerifier<'a, DL> {
    data_loader: &'a DL,
    consensus: &'a Consensus,
}

impl<'a, DL: HeaderFieldsProvider> HeaderVerifier<'a, DL> {
    /// Crate new HeaderVerifier
    pub fn new(data_loader: &'a DL, consensus: &'a Consensus) -> Self {
        HeaderVerifier {
            consensus,
            data_loader,
        }
    }
}

impl<DL: HeaderFieldsProvider> HeaderVerifier<'_, DL> {
    pub(crate) fn verify_at(&self, header: &HeaderView, now: u64) -> Result<(), Error> {
        let asert = self.consensus.asert_at(header.number());
        if let Some(asert) = asert {
            let expected = asert.compact_target(header.number(), header.timestamp());
            if header.compact_target() != expected {
                return Err(EpochError::TargetMismatch {
                    expected,
                    actual: header.compact_target(),
                }
                .into());
            }
        }
        PowVerifier::new(header, self.consensus.pow_engine().as_ref()).verify()?;
        let parent_fields = self
            .data_loader
            .get_header_fields(&header.parent_hash())
            .ok_or_else(|| UnknownParentError {
                parent_hash: header.parent_hash(),
            })?;
        NumberVerifier::new(parent_fields.number, header).verify()?;
        EpochVerifier::new(parent_fields.epoch, header).verify()?;
        let (median_block_count, allowed_future) = if asert.is_some() {
            (
                Asert::MEDIAN_TIME_BLOCK_COUNT,
                Asert::ALLOWED_FUTURE_BLOCKTIME,
            )
        } else {
            (
                self.consensus.median_time_block_count(),
                ALLOWED_FUTURE_BLOCKTIME,
            )
        };
        TimestampVerifier {
            header,
            data_loader: self.data_loader,
            median_block_count,
            now,
        }
        .verify_with_future_limit(allowed_future)
    }
}

impl<DL: HeaderFieldsProvider> Verifier for HeaderVerifier<'_, DL> {
    type Target = HeaderView;

    fn verify(&self, header: &Self::Target) -> Result<(), Error> {
        self.verify_at(header, unix_time_as_millis())
    }
}

/// Checks a header timestamp against its ancestry and the node clock.
pub struct TimestampVerifier<'a, DL> {
    header: &'a HeaderView,
    data_loader: &'a DL,
    median_block_count: usize,
    now: u64,
}

impl<'a, DL: HeaderFieldsProvider> TimestampVerifier<'a, DL> {
    /// Creates a timestamp verifier using the current node clock.
    pub fn new(data_loader: &'a DL, header: &'a HeaderView, median_block_count: usize) -> Self {
        TimestampVerifier {
            data_loader,
            header,
            median_block_count,
            now: unix_time_as_millis(),
        }
    }

    /// Verifies timestamps using the legacy future limit.
    pub fn verify(&self) -> Result<(), Error> {
        self.verify_with_future_limit(ALLOWED_FUTURE_BLOCKTIME)
    }

    /// Verifies the median timestamp and the rule's future limit in milliseconds.
    pub fn verify_with_future_limit(&self, allowed_future: u64) -> Result<(), Error> {
        // skip genesis block
        if self.header.is_genesis() {
            return Ok(());
        }

        let min = self.data_loader.block_median_time(
            &self.header.data().raw().parent_hash(),
            self.median_block_count,
        );
        if self.header.timestamp() <= min {
            return Err(TimestampError::BlockTimeTooOld {
                min,
                actual: self.header.timestamp(),
            }
            .into());
        }
        let max = self.now.saturating_add(allowed_future);
        if self.header.timestamp() > max {
            return Err(TimestampError::BlockTimeTooNew {
                max,
                actual: self.header.timestamp(),
            }
            .into());
        }
        Ok(())
    }
}

/// Checks if the block number of the given header matches the expected number,
/// which is the parent block's number + 1.
pub struct NumberVerifier<'a> {
    parent: BlockNumber,
    header: &'a HeaderView,
}

impl<'a> NumberVerifier<'a> {
    pub fn new(parent: BlockNumber, header: &'a HeaderView) -> Self {
        NumberVerifier { parent, header }
    }

    pub fn verify(&self) -> Result<(), Error> {
        if self.header.number() != self.parent + 1 {
            return Err(NumberError {
                expected: self.parent + 1,
                actual: self.header.number(),
            }
            .into());
        }
        Ok(())
    }
}

pub struct EpochVerifier<'a> {
    parent: EpochNumberWithFraction,
    header: &'a HeaderView,
}

impl<'a> EpochVerifier<'a> {
    pub fn new(parent: EpochNumberWithFraction, header: &'a HeaderView) -> Self {
        EpochVerifier { parent, header }
    }

    pub fn verify(&self) -> Result<(), Error> {
        if !self.header.epoch().is_well_formed() {
            return Err(EpochError::Malformed {
                value: self.header.epoch(),
            }
            .into());
        }
        if !self.parent.is_genesis() && !self.header.epoch().is_successor_of(self.parent) {
            return Err(EpochError::NonContinuous {
                current: self.header.epoch(),
                parent: self.parent,
            }
            .into());
        }
        Ok(())
    }
}

pub struct PowVerifier<'a> {
    header: &'a HeaderView,
    pow: &'a dyn PowEngine,
}

impl<'a> PowVerifier<'a> {
    pub fn new(header: &'a HeaderView, pow: &'a dyn PowEngine) -> Self {
        PowVerifier { header, pow }
    }

    pub fn verify(&self) -> Result<(), Error> {
        if self.pow.verify(&self.header.data()) {
            Ok(())
        } else {
            Err(PowError::InvalidNonce.into())
        }
    }
}
