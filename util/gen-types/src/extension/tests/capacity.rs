use crate::{packed, prelude::*, vec};
use kryvon_occupied_capacity::{Capacity, capacity_bytes};

#[test]
fn script_occupied_capacity() {
    let testcases = vec![
        (vec![], 32 + 1),
        (vec![0], 1 + 32 + 1),
        (vec![1], 1 + 32 + 1),
        (vec![0, 0], 2 + 32 + 1),
    ];
    for (args, kryvon) in testcases.into_iter() {
        let script = packed::Script::new_builder().args(args).build();
        let expect = Capacity::bytes(kryvon).unwrap();
        assert_eq!(script.occupied_capacity().unwrap(), expect);
    }
}

#[test]
fn min_cell_output_capacity() {
    let lock = packed::Script::new_builder().build();
    let output = packed::CellOutput::new_builder().lock(lock).build();
    assert_eq!(
        output.occupied_capacity(Capacity::zero()).unwrap(),
        capacity_bytes!(41)
    );
}

#[test]
fn native_minimum_and_free_capacity_boundaries() {
    let lock = packed::Script::new_builder().args([0u8; 32]).build();
    let output = packed::CellOutput::new_builder().lock(lock).build();
    let minimum = 730_000_000;
    assert_eq!(
        output.occupied_capacity(Capacity::zero()).unwrap().as_u64(),
        minimum
    );
    for amount in [0, 1, minimum - 1, minimum, minimum + 1, 8_500_000_000] {
        let cell = output
            .clone()
            .as_builder()
            .capacity(Capacity::shannons(amount))
            .build();
        assert_eq!(
            cell.is_lack_of_capacity(Capacity::zero()).unwrap(),
            amount < minimum
        );
        assert_eq!(
            cell.free_capacity(Capacity::zero()).unwrap().as_u64(),
            amount.saturating_sub(minimum)
        );
        assert_eq!(
            cell.occupied_capacity(Capacity::zero()).unwrap().as_u64(),
            minimum
        );
    }
    assert_eq!(
        output
            .occupied_capacity(Capacity::bytes(1).unwrap())
            .unwrap()
            .as_u64(),
        740_000_000
    );
    let typed = output
        .clone()
        .as_builder()
        .type_(Some(packed::Script::new_builder().args([0u8; 2]).build()))
        .build();
    assert_eq!(
        typed.occupied_capacity(Capacity::zero()).unwrap().as_u64(),
        (73 + 35) * 10_000_000
    );
    assert!(
        output
            .occupied_capacity(Capacity::shannons(u64::MAX))
            .is_err()
    );
}
