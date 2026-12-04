use super::*;
use kryvon_types::{core::QUARKS_PER_KRVN, packed::CellbaseWitness, prelude::*};

#[test]
fn mainnet_genesis_uses_cpu_mining_target() {
    let consensus = load_spec_by_name("kryvon").build_consensus().unwrap();
    let genesis = consensus.genesis_block();
    assert_eq!(genesis.timestamp(), 1_796_034_540_000);
    assert_eq!(genesis.compact_target(), 0x1e02_cbd3);
    assert_eq!(genesis.difficulty(), kryvon_types::U256::from(6_000_030u64));
    assert_eq!(
        consensus.genesis_epoch_ext().compact_target(),
        genesis.compact_target()
    );
}

#[test]
fn exact_premine_and_zero_extra_genesis_issuance() {
    let expected_address = "kry1ql34pfmazrhdfs05xx4yu93sp2yepg7s7xppnmduwqgntl660nyyq6zrd7k";
    let recipient = kryvon_crypto::address::recipient_hash(expected_address).unwrap();
    for name in ["kryvon", "kryvon_testnet", "kryvon_dev", "kryvon_staging"] {
        let spec = load_spec_by_name(name);
        let genesis = spec.build_genesis().unwrap();
        assert_eq!(genesis.transactions().len(), 1);
        assert_eq!(genesis.data().header().as_slice().len(), 176);
        let tx = &genesis.transactions()[0];
        assert_eq!(tx.outputs().len(), 1);
        let amount = 3_000_000 * QUARKS_PER_KRVN;
        assert_eq!(tx.outputs_capacity().unwrap().as_u64(), amount);
        let output = tx.outputs().get(0).unwrap();
        assert_eq!(output.lock().args().raw_data().as_ref(), recipient);
        assert!(output.type_().is_none());
        assert!(tx.outputs_data().get(0).unwrap().is_empty());
        let total = genesis.transactions()[0].outputs_capacity().unwrap();
        assert_eq!(total.as_u64(), amount);
        let witness =
            CellbaseWitness::from_slice(&tx.witnesses().get(0).unwrap().raw_data()).unwrap();
        assert_eq!(
            witness.message().raw_data().as_ref(),
            spec.genesis.genesis_cell.message.as_bytes()
        );
    }
}

#[test]
fn genesis_cannot_claim_reward_dust_exception_and_sums_are_checked() {
    let mut spec = load_spec_by_name("kryvon");
    for amount in [0, 1, 729_999_999, 730_000_000] {
        spec.genesis.issued_cells.truncate(1);
        spec.genesis.issued_cells[0].capacity = Capacity::shannons(amount);
        let mut change = spec.genesis.issued_cells[0].clone();
        change.capacity = Capacity::shannons(crate::issuance::PREMINE - amount);
        spec.genesis.issued_cells.push(change);
        assert_eq!(spec.build_genesis().is_ok(), amount >= 730_000_000);
    }
    spec.genesis.issued_cells[0].capacity = Capacity::shannons(u64::MAX);
    spec.genesis
        .issued_cells
        .push(spec.genesis.issued_cells[0].clone());
    assert!(spec.build_genesis().is_err());
}

#[test]
fn legacy_activation_settings_are_rejected() {
    assert!(toml::from_str::<Params>("[hardfork]\nkryvon2023 = 12293").is_err());
    assert!(
        toml::from_str::<Params>("starting_block_limiting_dao_withdrawing_lock = 10000000")
            .is_err()
    );
}

#[test]
fn genesis_rejects_wrong_total_and_legacy_monetary_overrides() {
    let mut spec = load_spec_by_name("kryvon");
    for amount in [
        crate::issuance::PREMINE - 1,
        crate::issuance::PREMINE + 1,
        crate::issuance::MAX_SUPPLY + 1,
    ] {
        spec.genesis.issued_cells[0].capacity = Capacity::shannons(amount);
        assert!(
            spec.build_genesis()
                .unwrap_err()
                .to_string()
                .contains("exactly 3,000,000")
        );
    }
    for params in [
        "initial_primary_epoch_reward = 1",
        "secondary_epoch_reward = 1",
        "primary_epoch_reward_halving_interval = 1",
    ] {
        assert!(toml::from_str::<Params>(params).is_err());
    }
}
