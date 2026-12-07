use numext_fixed_uint::prelude::UintConvert;
use numext_fixed_uint::{U256, U512, u512};

/// The minimal difficulty that can be represented in the compact format.
pub const DIFF_TWO: u32 = 0x2080_0000;

const ONE: U256 = U256::one();
// ONE << 256
const HSPACE: U512 = u512!("0x10000000000000000000000000000000000000000000000000000000000000000");

fn target_to_difficulty(target: &U256) -> U256 {
    if target == &ONE {
        U256::max_value()
    } else {
        let (target, _): (U512, bool) = target.convert_into();
        (HSPACE / target).convert_into().0
    }
}

/// Converts a nonzero difficulty into its full-precision PoW target.
pub fn difficulty_to_target(difficulty: &U256) -> U256 {
    if difficulty == &ONE {
        U256::max_value()
    } else {
        let (difficulty, _): (U512, bool) = difficulty.convert_into();
        (HSPACE / difficulty).convert_into().0
    }
}

/// Scales a target by 2^(delay / half_life) using the integer ASERT approximation.
/// `half_life` is positive and at most `u64::MAX` milliseconds.
pub fn asert_target(anchor: &U256, delay: i128, half_life: u64, pow_limit: &U256) -> U256 {
    // Bound individual work so cumulative work fits in U256 at any u64 height.
    let min_target = U256::one() << 128u32;
    let half_life = i128::from(half_life);
    let integral = delay.div_euclid(half_life);
    if integral >= 256 {
        return pow_limit.clone();
    }
    if integral <= -256 {
        return min_target;
    }

    // Q16 approximation from https://upgradespecs.bitcoincashnode.org/2020-11-15-asert/.
    let fraction = (delay.rem_euclid(half_life) * 65_536 / half_life) as u128;
    let factor = 65_536
        + ((195_766_423_245_049 + (971_821_376 + 5_127 * fraction) * fraction) * fraction
            + (1 << 47))
            / (1 << 48);
    let (anchor, _): (U512, bool) = anchor.convert_into();
    let product = anchor * (factor as u64);
    let shift = integral as i32 - 16;
    let scaled = if shift < 0 {
        product >> shift.unsigned_abs()
    } else {
        product << (shift as u32)
    };
    let (wide_limit, _): (U512, bool) = pow_limit.convert_into();
    if scaled >= wide_limit {
        pow_limit.clone()
    } else {
        let (target, _): (U256, bool) = scaled.convert_into();
        target.max(min_target)
    }
}
/**
* the original nBits implementation inherits properties from a signed data class,
* allowing the target threshold to be negative if the high bit of the significand is set.
* This is useless—the header hash is treated as an unsigned number,
* so it can never be equal to or lower than a negative target threshold.
*
*
* The "compact" format is a representation of a whole
* number N using an unsigned 32bit number similar to a
* floating point format.
* The most significant 8 bits are the unsigned exponent of base 256.
* This exponent can be thought of as "number of bytes of N".
* The lower 24 bits are the mantissa.
* N = mantissa * 256^(exponent-3)
*/
fn get_low64(target: &U256) -> u64 {
    target.0[0]
}

/// Converts PoW target into compact format of difficulty.
pub fn target_to_compact(target: U256) -> u32 {
    let bits = 256 - target.leading_zeros();
    let exponent = u64::from(bits.div_ceil(8));
    let mut compact = if exponent <= 3 {
        get_low64(&target) << (8 * (3 - exponent))
    } else {
        get_low64(&(target >> (8 * (exponent - 3))))
    };

    compact |= exponent << 24;
    compact as u32
}

/// Converts compact format of difficulty to PoW target.
pub fn compact_to_target(compact: u32) -> (U256, bool) {
    let exponent = compact >> 24;
    let mut mantissa = U256::from(compact & 0x00ff_ffff);

    let mut ret;
    if exponent <= 3 {
        mantissa >>= 8 * (3 - exponent);
        ret = mantissa.clone();
    } else {
        ret = mantissa.clone();
        ret <<= 8 * (exponent - 3);
    }

    let overflow = !mantissa.is_zero() && (exponent > 32);
    (ret, overflow)
}

/// Converts compact format of difficulty to the decoded difficulty.
pub fn compact_to_difficulty(compact: u32) -> U256 {
    let (target, overflow) = compact_to_target(compact);
    if target.is_zero() || overflow {
        return U256::zero();
    }
    target_to_difficulty(&target)
}

/// Converts difficulty into the compact format.
pub fn difficulty_to_compact(difficulty: U256) -> u32 {
    let target = difficulty_to_target(&difficulty);
    target_to_compact(target)
}
