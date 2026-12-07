use kryvon_resource::Resource;
use kryvon_types::{H256, core::Capacity};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{ChainSpec, Params, build_genesis_epoch_ext};

mod consensus;
mod genesis;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SpecHashes {
    pub spec_hash: H256,
    pub genesis: H256,
    pub cellbase: H256,
}

fn load_spec_by_name(name: &str) -> ChainSpec {
    let res = if name == "kryvon" {
        Resource::bundled("specs/mainnet.toml".to_string())
    } else {
        let base_name = name.strip_prefix("kryvon_").unwrap();
        Resource::bundled(format!("specs/{base_name}.toml"))
    };

    ChainSpec::load_from(&res).expect("load spec by name")
}

#[test]
fn mainnet_asert_only_upgrades_the_official_spec() {
    let mut spec = load_spec_by_name("kryvon");
    let asert = spec.params.asert.unwrap();
    assert_eq!(asert.anchor_height, 10_626);
    assert_eq!(asert.anchor_timestamp, 1_796_648_400_000);
    assert_eq!(asert.anchor_difficulty, 6_000_030);
    assert_eq!(asert.half_life, 1_800);
    let legacy_hash = ChainSpec::LEGACY_MAINNET_HASH;
    assert_eq!(
        spec.mainnet_asert_upgrade().unwrap(),
        Some((legacy_hash.clone().into(), 10_626))
    );
    let consensus = spec.build_consensus().unwrap();
    assert!(consensus.asert_at(10_625).is_none());
    assert_eq!(
        consensus
            .asert_at(10_626)
            .unwrap()
            .compact_target(10_626, asert.anchor_timestamp),
        spec.genesis.compact_target,
    );
    spec.params.asert = None;
    let legacy = ChainSpec::load_from(&Resource::raw(toml::to_string(&spec).unwrap())).unwrap();
    assert_eq!(H256::from(legacy.hash.clone()), legacy_hash);
    assert!(legacy.mainnet_asert_upgrade().unwrap().is_none());
    spec.params.asert = Some(crate::consensus::AsertParams {
        anchor_timestamp: asert.anchor_timestamp + 1,
        ..asert
    });
    let custom = ChainSpec::load_from(&Resource::raw(toml::to_string(&spec).unwrap())).unwrap();
    assert!(custom.mainnet_asert_upgrade().unwrap().is_none());
}

#[test]
fn test_bundled_specs() {
    let hashes: HashMap<String, SpecHashes> =
        toml::from_str(include_str!("../../../docs/hashes.toml")).unwrap();
    for (name, expected) in hashes {
        let spec = load_spec_by_name(&name);
        let consensus = spec.build_consensus().unwrap();
        assert_eq!(H256::from(consensus.genesis_hash()), expected.genesis);
        assert_eq!(
            H256::from(consensus.genesis_block().transactions()[0].hash()),
            expected.cellbase
        );
        assert_eq!(H256::from(spec.hash.clone()), expected.spec_hash);
        assert_eq!(consensus.genesis_block().transactions().len(), 1);
        let tx = &consensus.genesis_block().transactions()[0];
        assert_eq!(tx.outputs().len(), spec.genesis.issued_cells.len());
        for (output, allocation) in tx.outputs().into_iter().zip(&spec.genesis.issued_cells) {
            kryvon_crypto::transaction::validate_payment_output(&output).unwrap();
            assert_eq!(Capacity::from(output.capacity()), allocation.capacity);
        }
    }
}

#[test]
fn native_genesis_rejects_programmable_allocations_and_bootstrap() {
    let mut spec = load_spec_by_name("kryvon_dev");
    spec.genesis.issued_cells[0].type_ = Some(kryvon_jsonrpc_types::Script::default());
    assert!(spec.build_genesis().is_err());
    let mut spec = load_spec_by_name("kryvon_dev");
    spec.genesis.bootstrap_lock.args = kryvon_jsonrpc_types::JsonBytes::default();
    assert!(spec.build_genesis().is_err());
}

#[test]
fn test_default_params() {
    let params: Params = toml::from_str("").unwrap();
    let expected = Params::default();
    assert_eq!(params, expected);

    let test_params: &str = r#"
            genesis_epoch_length = 100
        "#;

    let params: Params = toml::from_str(test_params).unwrap();
    let expected = Params {
        genesis_epoch_length: Some(100),
        ..Default::default()
    };

    assert_eq!(params, expected);

    let test_params: &str = r#"
            max_block_bytes = 100
        "#;

    let params: Params = toml::from_str(test_params).unwrap();
    let expected = Params {
        max_block_bytes: Some(100),
        ..Default::default()
    };

    assert_eq!(params, expected);

    let test_params: &str = r#"
            max_block_proposals_limit = 100
        "#;

    let params: Params = toml::from_str(test_params).unwrap();
    let expected = Params {
        max_block_proposals_limit: Some(100),
        ..Default::default()
    };

    assert_eq!(params, expected);

    let test_params: &str = r#"
            orphan_rate_target = [1, 40]
        "#;

    let params: Params = toml::from_str(test_params).unwrap();
    let expected = Params {
        orphan_rate_target: Some((1, 40)),
        ..Default::default()
    };

    assert_eq!(params, expected);
}

#[test]
fn test_invalid_consensus_params_are_rejected() {
    fn assert_invalid_params(mut spec: ChainSpec, params: Params, expected: &str) {
        spec.params = params;
        let err = match spec.build_consensus() {
            Ok(_) => panic!("invalid params were accepted"),
            Err(err) => err,
        };
        assert!(
            err.to_string().contains(expected),
            "unexpected error: {err}"
        );
    }

    let spec = load_spec_by_name("kryvon_dev");

    assert_invalid_params(
        spec.clone(),
        Params {
            genesis_epoch_length: Some(0),
            ..Default::default()
        },
        "genesis_epoch_length must be non-zero",
    );

    assert_invalid_params(
        spec.clone(),
        Params {
            epoch_duration_target: Some(0),
            ..Default::default()
        },
        "epoch_duration_target must be non-zero",
    );

    assert_invalid_params(
        spec.clone(),
        Params {
            orphan_rate_target: Some((1, 0)),
            ..Default::default()
        },
        "orphan_rate_target denominator must be non-zero",
    );

    assert_invalid_params(
        spec.clone(),
        Params {
            genesis_epoch_length: Some(u64::MAX),
            orphan_rate_target: Some((u32::MAX, 1)),
            ..Default::default()
        },
        "genesis_epoch_length * orphan_rate_target numerator overflows",
    );

    assert_invalid_params(
        spec,
        Params {
            genesis_epoch_length: Some(u64::MAX),
            orphan_rate_target: Some((1, u32::MAX)),
            ..Default::default()
        },
        "genesis_epoch_length + genesis_orphan_count overflows",
    );
}

#[test]
fn test_params_skip_serializing_if_option_is_none() {
    let default = Params::default();

    let serialized: Vec<u8> = toml::to_vec(&default).unwrap();
    let except: Vec<u8> = vec![];

    assert_eq!(serialized, except);
}

#[test]
fn test_default_genesis_epoch_ext() {
    use kryvon_types::core::EpochExt;
    use kryvon_types::{U256, packed};

    let params = Params::default();
    let compact_target = 0x1a08a97e;
    let genesis_epoch_length = 1743;

    let genesis_epoch_ext = build_genesis_epoch_ext(
        compact_target,
        genesis_epoch_length,
        params.epoch_duration_target(),
        params.orphan_rate_target(),
    );

    // hard code mainnet
    let expected = EpochExt::new_builder()
        .number(0)
        .previous_epoch_hash_rate(U256::from(0x3aa602ee1f497u64))
        .last_block_hash_in_previous_epoch(packed::Byte32::zero())
        .start_number(0)
        .length(genesis_epoch_length)
        .compact_target(compact_target)
        .build();

    assert_eq!(genesis_epoch_ext, expected);
}
