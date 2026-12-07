use super::{Consensus, MILLISECONDS_IN_A_SECOND, MIN_BLOCK_INTERVAL};
use kryvon_traits::HeaderFieldsProvider;
use kryvon_types::{
    U256,
    core::BlockNumber,
    packed::Byte32,
    utilities::{
        asert_target, compact_to_difficulty, compact_to_target, difficulty_to_target,
        target_to_compact,
    },
};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// Activation and anchor shared by all nodes on a chain.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AsertParams {
    /// First block using per-block difficulty.
    pub anchor_height: BlockNumber,
    /// Scheduled timestamp at the anchor height, in Unix milliseconds.
    pub anchor_timestamp: u64,
    /// Expected work at the anchor timestamp.
    pub anchor_difficulty: u64,
    /// Number of seconds to double the target at a fixed height.
    pub half_life: u64,
}

/// Validated parameters and precomputed targets for a chain using ASERT.
#[derive(Clone, Debug)]
pub struct Asert {
    anchor_height: BlockNumber,
    anchor_timestamp: u64,
    half_life_ms: u64,
    anchor_target: U256,
    pow_limit: U256,
}

impl Asert {
    /// Number of preceding blocks used to verify timestamps after activation.
    pub const MEDIAN_TIME_BLOCK_COUNT: usize = 11;
    /// Maximum future drift in milliseconds after activation.
    pub const ALLOWED_FUTURE_BLOCKTIME: u64 = 120 * MILLISECONDS_IN_A_SECOND;

    /// Validates the anchor and prepares the target using the genesis PoW limit.
    pub fn new(params: AsertParams, genesis_compact_target: u32) -> Result<Self, &'static str> {
        let half_life_ms = params
            .half_life
            .checked_mul(MILLISECONDS_IN_A_SECOND)
            .filter(|&value| value != 0)
            .ok_or("invalid ASERT half_life")?;
        if params.anchor_height == 0
            || params.anchor_timestamp == 0
            || params.anchor_difficulty == 0
        {
            return Err("ASERT anchor height, timestamp and difficulty must be nonzero");
        }
        let anchor_difficulty = U256::from(params.anchor_difficulty);
        let anchor_target = difficulty_to_target(&anchor_difficulty);
        let (pow_limit, overflow) = compact_to_target(genesis_compact_target);
        // Inverting the rounded genesis difficulty can give a slightly larger target.
        if overflow
            || (anchor_target > pow_limit
                && anchor_difficulty != compact_to_difficulty(genesis_compact_target))
        {
            return Err("ASERT anchor target exceeds the genesis PoW limit");
        }
        Ok(Self {
            anchor_height: params.anchor_height,
            anchor_timestamp: params.anchor_timestamp,
            half_life_ms,
            anchor_target: anchor_target.min(pow_limit.clone()),
            pow_limit,
        })
    }

    /// Expected compact target for a candidate's own height and timestamp.
    pub fn compact_target(&self, height: BlockNumber, timestamp: u64) -> u32 {
        let block_spacing_ms = i128::from(MIN_BLOCK_INTERVAL * MILLISECONDS_IN_A_SECOND);
        let delay = i128::from(timestamp)
            - i128::from(self.anchor_timestamp)
            - block_spacing_ms * (i128::from(height) - i128::from(self.anchor_height));
        target_to_compact(asert_target(
            &self.anchor_target,
            delay,
            self.half_life_ms,
            &self.pow_limit,
        ))
    }

    /// Median timestamp ending at the candidate's parent.
    pub fn median_time(headers: &impl HeaderFieldsProvider, parent: &Byte32) -> u64 {
        headers.block_median_time(parent, Self::MEDIAN_TIME_BLOCK_COUNT)
    }
}

impl Consensus {
    /// Returns the ASERT rules if they are active at this height.
    pub fn asert_at(&self, height: BlockNumber) -> Option<&Asert> {
        self.asert
            .as_ref()
            .filter(|asert| height >= asert.anchor_height)
    }

    /// Selects the candidate target for the active difficulty rule.
    pub fn block_compact_target(
        &self,
        height: BlockNumber,
        timestamp: u64,
        epoch_target: u32,
    ) -> u32 {
        self.asert_at(height).map_or(epoch_target, |asert| {
            asert.compact_target(height, timestamp)
        })
    }
}
