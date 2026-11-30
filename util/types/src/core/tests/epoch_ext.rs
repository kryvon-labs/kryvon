use crate::core::EpochNumberWithFraction;

#[test]
fn test_minimum_epoch_number_after_n_blocks_handles_large_n() {
    let epoch = EpochNumberWithFraction::new(1, 1, 10);

    assert_eq!(epoch.minimum_epoch_number_after_n_blocks(u64::MAX), 2);
}
