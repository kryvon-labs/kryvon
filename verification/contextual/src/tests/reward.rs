//! Exact due amounts are injected fixtures, not assertions about the issuance schedule.
use crate::contextual_block_verifier::RewardVerifier;
use kryvon_store::ChainDB;
use kryvon_types::{
    bytes::Bytes,
    core::{Capacity, TransactionBuilder, TransactionView},
    packed::{CellInput, CellOutput, OutPoint, Script},
    prelude::*,
};

fn lock() -> Script {
    Script::new_builder()
        .code_hash(kryvon_crypto::transaction::SQISIGN_LOCK_CODE_HASH)
        .args([0x42; 32])
        .build()
}

fn fixture(amount: u64) -> TransactionView {
    let tx = TransactionBuilder::default()
        .input(CellInput::new_cellbase_input(12))
        .witness(lock().into_witness());
    if amount == 0 {
        tx.build()
    } else {
        tx.output(
            CellOutput::new_builder()
                .capacity(Capacity::shannons(amount))
                .lock(lock())
                .build(),
        )
        .output_data(Bytes::new())
        .build()
    }
}

#[test]
fn exact_reward_boundaries_and_fourth_to_fifth_era_fixtures() {
    for amount in [
        0,
        1,
        729_999_999,
        730_000_000,
        8_500_000_000,
        1_062_500_000,
        531_250_000,
        u64::MAX,
    ] {
        let tx = fixture(amount);
        assert!(
            RewardVerifier::<ChainDB>::verify_output(&tx, &lock(), Capacity::shannons(amount), 12)
                .is_ok()
        );
        if amount > 0 {
            assert_eq!(tx.outputs_capacity().unwrap().as_u64(), amount);
            assert_eq!(
                tx.outputs()
                    .get(0)
                    .unwrap()
                    .occupied_capacity(Capacity::zero())
                    .unwrap()
                    .as_u64(),
                730_000_000
            );
            assert_eq!(
                tx.outputs()
                    .get(0)
                    .unwrap()
                    .free_capacity(Capacity::zero())
                    .unwrap()
                    .as_u64(),
                amount.saturating_sub(730_000_000)
            );
            assert!(
                RewardVerifier::<ChainDB>::verify_output(
                    &fixture(0),
                    &lock(),
                    Capacity::shannons(amount),
                    12
                )
                .is_err()
            );
        }
    }
}

#[test]
fn reward_exception_rejects_ordinary_genesis_split_data_type_wrong_recipient_and_amount() {
    let tx = fixture(1);
    let ordinary = tx
        .as_advanced_builder()
        .set_inputs(vec![CellInput::new(OutPoint::new([1; 32].pack(), 0), 0)])
        .build();
    let genesis = tx
        .as_advanced_builder()
        .set_inputs(vec![CellInput::new_cellbase_input(0)])
        .build();
    let output = tx.outputs().get(0).unwrap();
    let split = tx
        .as_advanced_builder()
        .output(output.clone())
        .output_data(Bytes::new())
        .build();
    let data = tx
        .as_advanced_builder()
        .set_outputs_data(vec![Bytes::from(vec![1]).pack()])
        .build();
    let typed = tx
        .as_advanced_builder()
        .set_outputs(vec![
            output.clone().as_builder().type_(Some(lock())).build(),
        ])
        .build();
    let wrong_owner = tx
        .as_advanced_builder()
        .set_outputs(vec![
            output
                .clone()
                .as_builder()
                .lock(
                    Script::new_builder()
                        .code_hash(kryvon_crypto::transaction::SQISIGN_LOCK_CODE_HASH)
                        .args([0x43; 32])
                        .build(),
                )
                .build(),
        ])
        .build();
    for invalid in [
        ordinary,
        genesis,
        split,
        data,
        typed,
        wrong_owner,
        fixture(2),
        fixture(730_000_000),
    ] {
        assert!(
            RewardVerifier::<ChainDB>::verify_output(&invalid, &lock(), Capacity::one(), 12)
                .is_err()
        );
    }
    assert!(RewardVerifier::<ChainDB>::verify_output(&tx, &lock(), Capacity::one(), 0).is_err());
    assert!(RewardVerifier::<ChainDB>::verify_output(&tx, &lock(), Capacity::zero(), 12).is_err());
    let zero_cell = tx
        .as_advanced_builder()
        .set_outputs(vec![
            output
                .clone()
                .as_builder()
                .capacity(Capacity::zero())
                .build(),
        ])
        .build();
    assert!(
        RewardVerifier::<ChainDB>::verify_output(&zero_cell, &lock(), Capacity::zero(), 12)
            .is_err()
    );
    let data_without_output = fixture(0)
        .as_advanced_builder()
        .output_data(Bytes::new())
        .build();
    assert!(
        RewardVerifier::<ChainDB>::verify_output(
            &data_without_output,
            &lock(),
            Capacity::zero(),
            12
        )
        .is_err()
    );
    let overflow = fixture(u64::MAX)
        .as_advanced_builder()
        .output(output)
        .output_data(Bytes::new())
        .build();
    assert!(overflow.outputs_capacity().is_err());
}
