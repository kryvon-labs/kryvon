use serde::{Deserialize, Serialize};

/// KRYVON capacity.
///
/// It is encoded as u64 quarks; 1 KRVN = 1,000,000,000 quarks.
#[derive(
    Debug, Clone, Copy, Default, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Capacity(u64);

/// Represents the ratio `numerator / denominator`, where `numerator` and `denominator` are both
/// unsigned 64-bit integers.
#[derive(Clone, PartialEq, Debug, Eq, Copy, Deserialize, Serialize)]
pub struct Ratio {
    /// Numerator.
    numer: u64,
    /// Denominator.
    denom: u64,
}

impl Ratio {
    /// Creates a ratio numer / denom.
    pub const fn new(numer: u64, denom: u64) -> Self {
        Self { numer, denom }
    }

    /// The numerator in ratio numerator / denominator.
    pub fn numer(&self) -> u64 {
        self.numer
    }

    /// The denominator in ratio numerator / denominator.
    pub fn denom(&self) -> u64 {
        self.denom
    }
}

/// Conversion into `Capacity`.
pub trait IntoCapacity {
    /// Converts `self` into `Capacity`.
    fn into_capacity(self) -> Capacity;
}

impl IntoCapacity for Capacity {
    fn into_capacity(self) -> Capacity {
        self
    }
}

impl IntoCapacity for u64 {
    fn into_capacity(self) -> Capacity {
        Capacity::shannons(self)
    }
}

impl IntoCapacity for u32 {
    fn into_capacity(self) -> Capacity {
        Capacity::shannons(u64::from(self))
    }
}

impl IntoCapacity for u16 {
    fn into_capacity(self) -> Capacity {
        Capacity::shannons(u64::from(self))
    }
}

impl IntoCapacity for u8 {
    fn into_capacity(self) -> Capacity {
        Capacity::shannons(u64::from(self))
    }
}

/// Quarks in one KRVN (nine decimal places).
pub const QUARKS_PER_KRVN: u64 = 1_000_000_000;
/// Storage collateral per logical occupied byte, whitepaper §5.5.1.
pub const Q_BYTE: u64 = 10_000_000;

/// Numeric errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Numeric overflow.
    Overflow,
}

impl ::std::fmt::Display for Error {
    fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
        write!(f, "OccupiedCapacity: overflow")
    }
}

impl ::std::error::Error for Error {}

/// Numeric operation result.
pub type Result<T> = ::std::result::Result<T, Error>;

impl Capacity {
    /// Capacity of zero quarks.
    pub const fn zero() -> Self {
        Capacity(0)
    }

    /// Capacity of one quark.
    pub const fn one() -> Self {
        Capacity(1)
    }

    /// Views the capacity as quarks.
    pub const fn shannons(val: u64) -> Self {
        Capacity(val)
    }

    /// Calculates storage collateral for logical occupied bytes.
    pub fn bytes(val: usize) -> Result<Self> {
        u64::try_from(val)
            .ok()
            .and_then(|bytes| bytes.checked_mul(Q_BYTE))
            .map(Capacity::shannons)
            .ok_or(Error::Overflow)
    }

    /// Views the capacity as quarks.
    pub fn as_u64(self) -> u64 {
        self.0
    }

    /// Adds self and rhs and checks overflow error.
    pub fn safe_add<C: IntoCapacity>(self, rhs: C) -> Result<Self> {
        self.0
            .checked_add(rhs.into_capacity().0)
            .map(Capacity::shannons)
            .ok_or(Error::Overflow)
    }

    /// Subtracts self and rhs and checks overflow error.
    pub fn safe_sub<C: IntoCapacity>(self, rhs: C) -> Result<Self> {
        self.0
            .checked_sub(rhs.into_capacity().0)
            .map(Capacity::shannons)
            .ok_or(Error::Overflow)
    }

    /// Multiplies self and rhs and checks overflow error.
    pub fn safe_mul<C: IntoCapacity>(self, rhs: C) -> Result<Self> {
        self.0
            .checked_mul(rhs.into_capacity().0)
            .map(Capacity::shannons)
            .ok_or(Error::Overflow)
    }

    /// Multiplies self with a ratio and checks overflow error.
    pub fn safe_mul_ratio(self, ratio: Ratio) -> Result<Self> {
        self.0
            .checked_mul(ratio.numer())
            .and_then(|ret| ret.checked_div(ratio.denom()))
            .map(Capacity::shannons)
            .ok_or(Error::Overflow)
    }
}

impl ::std::str::FromStr for Capacity {
    type Err = ::std::num::ParseIntError;

    fn from_str(s: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Capacity(s.parse::<u64>()?))
    }
}

impl ::std::fmt::Display for Capacity {
    fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}

impl ::std::fmt::LowerHex for Capacity {
    fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quark_denomination_and_checked_collateral() {
        assert_eq!(QUARKS_PER_KRVN, 1_000_000_000);
        assert_eq!(Q_BYTE, 10_000_000);
        assert_eq!(Capacity::bytes(73).unwrap().as_u64(), 730_000_000);
        let limit = usize::try_from(u64::MAX / Q_BYTE).unwrap_or(usize::MAX);
        assert_eq!(
            Capacity::bytes(limit).unwrap().as_u64(),
            limit as u64 * Q_BYTE
        );
        if limit < usize::MAX {
            assert_eq!(Capacity::bytes(limit + 1), Err(Error::Overflow));
            assert_eq!(Capacity::bytes(usize::MAX), Err(Error::Overflow));
        }
        assert_eq!(
            Capacity::shannons(u64::MAX).safe_add(1u64),
            Err(Error::Overflow)
        );
        assert_eq!(Capacity::zero().safe_sub(1u64), Err(Error::Overflow));
        assert_eq!(
            Capacity::shannons(u64::MAX).safe_mul(2u64),
            Err(Error::Overflow)
        );
        for bytes in [0, 1, 8, 33, 73, 74, 255, 65535] {
            assert_eq!(
                Capacity::bytes(bytes).unwrap().as_u64(),
                bytes as u64 * Q_BYTE
            );
        }
    }
}
