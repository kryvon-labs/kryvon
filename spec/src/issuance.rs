//! Fixed quark issuance from whitepaper §6. Genesis is not a mined block.

use kryvon_types::core::{BlockNumber, Capacity, CapacityResult, QUARKS_PER_KRVN};

/// The entire genesis allocation, in quarks.
pub const PREMINE: u64 = 3_000_000 * QUARKS_PER_KRVN;
/// The first mined-block subsidy, in quarks.
pub const INITIAL_BLOCK_REWARD: u64 = 8_500_000_000;
/// Number of mined blocks in each halving era.
pub const HALVING_INTERVAL: BlockNumber = 1_576_800;
/// Exact sum of all 33 positive subsidy eras, in quarks.
pub const MINEABLE_SUPPLY: u64 = 26_805_599_974_771_200;
/// Exact genesis plus mineable supply, in quarks.
pub const MAX_SUPPLY: u64 = PREMINE + MINEABLE_SUPPLY;

/// Subsidy earned at chain height `height`, independently of epoch length.
pub fn block_subsidy(height: BlockNumber) -> Capacity {
    Capacity::shannons(
        height
            .checked_sub(1)
            .and_then(|h| u32::try_from(h / HALVING_INTERVAL).ok())
            .and_then(|era| INITIAL_BLOCK_REWARD.checked_shr(era))
            .unwrap_or(0),
    )
}

/// Total earned issuance, including subsidies awaiting delayed payout.
pub fn total_issued(mut height: BlockNumber) -> CapacityResult<Capacity> {
    let mut total = Capacity::shannons(PREMINE);
    for era in 0..INITIAL_BLOCK_REWARD.ilog2() + 1 {
        let blocks = height.min(HALVING_INTERVAL);
        total =
            total.safe_add(Capacity::shannons(INITIAL_BLOCK_REWARD >> era).safe_mul(blocks)?)?;
        height -= blocks;
        if height == 0 {
            break;
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_schedule_and_all_era_boundaries() {
        assert_eq!(block_subsidy(0), Capacity::zero());
        assert_eq!(total_issued(0).unwrap().as_u64(), PREMINE);
        let mut cumulative = PREMINE;
        for era in 0..33 {
            let start = era * HALVING_INTERVAL + 1;
            let end = (era + 1) * HALVING_INTERVAL;
            let reward = INITIAL_BLOCK_REWARD >> era;
            assert_eq!(block_subsidy(start).as_u64(), reward);
            assert_eq!(block_subsidy(end).as_u64(), reward);
            assert_eq!(total_issued(start - 1).unwrap().as_u64(), cumulative);
            assert_eq!(total_issued(start).unwrap().as_u64(), cumulative + reward);
            cumulative = cumulative
                .checked_add(reward.checked_mul(HALVING_INTERVAL).unwrap())
                .unwrap();
            assert_eq!(total_issued(end).unwrap().as_u64(), cumulative);
        }
        assert_eq!(cumulative, 29_805_599_974_771_200);
        assert_eq!(cumulative - PREMINE, 26_805_599_974_771_200);
        assert_eq!(block_subsidy(6_307_200).as_u64(), 1_062_500_000);
        assert_eq!(block_subsidy(6_307_201).as_u64(), 531_250_000);
        assert_eq!(block_subsidy(52_034_400).as_u64(), 1);
        assert_eq!(block_subsidy(52_034_401).as_u64(), 0);
        assert_eq!(block_subsidy(u64::MAX).as_u64(), 0);
        assert_eq!(total_issued(u64::MAX).unwrap().as_u64(), MAX_SUPPLY);
    }

    #[test]
    fn issuance_is_monotonic_and_bounded_at_sampled_heights() {
        let mut height = 0u64;
        for _ in 0..1000 {
            height = height.wrapping_mul(6364136223846793005).wrapping_add(1);
            let height = height % (35 * HALVING_INTERVAL);
            let before = total_issued(height).unwrap();
            assert!(before.as_u64() <= MAX_SUPPLY);
            if let Some(next) = height.checked_add(1) {
                assert_eq!(
                    before.safe_add(block_subsidy(next)).unwrap(),
                    total_issued(next).unwrap()
                );
            }
        }
        assert!(
            Capacity::shannons(u64::MAX)
                .safe_add(Capacity::one())
                .is_err()
        );
    }
}
