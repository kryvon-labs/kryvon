use crate::core::{Capacity, FeeRate, capacity_bytes};

#[test]

fn test_fee_rate_calculate() {
    let fee_rate = FeeRate::calculate(capacity_bytes!(0), 0);
    assert_eq!(fee_rate.as_u64(), 0);

    let fee_rate = FeeRate::calculate(capacity_bytes!(100), 0);
    assert_eq!(fee_rate.as_u64(), 0);

    let fee_rate = FeeRate::calculate(capacity_bytes!(100), 100);
    assert_eq!(fee_rate.as_u64(), 10_000_000_000);
}

#[test]
fn compact_payment_default_fees_are_quarks() {
    let rate = FeeRate::from_u64(1000);
    for (payload, fee) in [(359, 363), (399, 403), (392, 396), (665, 669)] {
        assert_eq!(rate.fee(payload + 4).as_u64(), fee);
    }
    assert_eq!(crate::core::QUARKS_PER_KRVN, 1_000_000_000);
}
