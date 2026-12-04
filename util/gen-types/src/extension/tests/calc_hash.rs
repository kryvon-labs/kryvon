use crate::{
    packed::{self, ProposalShortIdVec, UncleBlockVec},
    prelude::*,
    vec,
};
use kryvon_fixed_hash::h256;

#[test]
fn proposals_hash() {
    let proposal1: packed::ProposalShortId = [1; 10].into();
    let proposal2 = [2; 10].into();
    let proposals: ProposalShortIdVec = vec![proposal1, proposal2].into();
    let expect = h256!("0xd1670e45af1deb9cc00951d71c09ce80932e7ddf9fb151d744436bd04ac4a562");
    assert_eq!(proposals.calc_proposals_hash(), expect.into());
}

#[test]
fn empty_proposals_hash() {
    let proposals = packed::ProposalShortIdVec::new_builder().build();
    let expect = h256!("0x0");
    assert_eq!(proposals.calc_proposals_hash(), expect.into());
}

#[test]
fn uncles_hash() {
    let uncle1_raw_header = packed::RawHeader::new_builder()
        .version(0u32)
        .compact_target(0x1e08_3126u32)
        .timestamp(0x5cd2_b117u64)
        .number(0x400u64)
        .epoch(0x0007_0800_1800_0001u64)
        .parent_hash(h256!(
            "0x8381df265c9442d5c27559b167892c5a6a8322871112d3cc8ef45222c6624831"
        ))
        .transactions_root(h256!(
            "0x12214693b8bd5c3d8f96e270dc8fe32b1702bd97630a9eab53a69793e6bc893f"
        ))
        .proposals_hash(h256!(
            "0xd1670e45af1deb9cc00951d71c09ce80932e7ddf9fb151d744436bd04ac4a562"
        ))
        .extra_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .build();
    let uncle1_header = packed::Header::new_builder()
        .raw(uncle1_raw_header)
        .nonce(0x5ff1_389a_f870_6543_11a2_bee6_1237u128)
        .build();
    let uncle1_proposals: ProposalShortIdVec = vec![
        Into::<packed::ProposalShortId>::into([1; 10]),
        [2; 10].into(),
    ]
    .into();
    let uncle1 = packed::UncleBlock::new_builder()
        .header(uncle1_header)
        .proposals(uncle1_proposals)
        .build();

    let uncle2_raw_header = packed::RawHeader::new_builder()
        .version(0u32)
        .compact_target(0x2001_0000u32)
        .timestamp(0x5cd2_1a16u64)
        .number(0x400u64)
        .epoch(0x0007_0800_1800_0001u64)
        .parent_hash(h256!(
            "0x8381df265c9442d5c27559b167892c5a6a8322871112d3cc8ef45222c6624831"
        ))
        .transactions_root(h256!(
            "0x12214693b8bd5c3d8f96e270dc8fe32b1702bd97630a9eab53a69793e6bc893f"
        ))
        .proposals_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .extra_hash(h256!(
            "0x0000000000000000000000000000000000000000000000000000000000000000"
        ))
        .build();
    let uncle2_header = packed::Header::new_builder()
        .raw(uncle2_raw_header)
        .nonce(0x2f39_2d41_cd70_024fu128)
        .build();
    let uncle2 = packed::UncleBlock::new_builder()
        .header(uncle2_header)
        .build();

    let uncles: UncleBlockVec = vec![uncle1, uncle2].into();
    let expect = h256!("0x51504117034c9f58db9aa8edbcd8a1ba72bee3fa3f61de676f47e5b3f41a2e5a");
    assert_eq!(uncles.calc_uncles_hash(), expect.into());
}

#[test]
fn empty_uncles_hash() {
    let uncles = packed::UncleBlockVec::new_builder().build();
    let expect = h256!("0x0");
    assert_eq!(uncles.calc_uncles_hash(), expect.into());
}

#[test]
fn empty_script_hash() {
    let script = packed::Script::new_builder().build();
    let expect = h256!("0x77c93b0632b5b6c3ef922c5b7cea208fb0a7c427a13d50e13d3fefad17e0c590");
    assert_eq!(script.calc_script_hash(), expect.into());
}

#[test]
fn native_payment_script_hash() {
    let script = packed::Script::new_builder()
        .code_hash(crate::core::SQISIGN_LOCK_CODE_HASH)
        .args([0; 32])
        .build();
    let expect = h256!("0x3b146f8138b2605067421b76c068abe4098265ea80c2a8e91988bc027dcd0baf");
    assert_eq!(script.calc_script_hash(), expect.into());
}

#[test]
fn one_arg_script_hash() {
    let script = packed::Script::new_builder().args([1]).build();
    let expect = h256!("0x67951b34bce20cb71b7e235c1f8cda259628d99d94825bffe549c23b4dd2930f");
    assert_eq!(script.calc_script_hash(), expect.into());
}

#[test]
fn dao_free_header_known_answer_and_legacy_size_rejection() {
    let header = packed::Header::default();
    assert_eq!(packed::RawHeader::TOTAL_SIZE, 160);
    assert_eq!(packed::Header::TOTAL_SIZE, 176);
    assert_eq!(header.as_slice().len(), 176);
    assert_eq!(
        header.calc_header_hash(),
        h256!("0xd7eeeceb16a16f21052718284fe847d7691920daccbf335f4b713b869f04b2a3").into()
    );
    assert!(packed::HeaderReader::verify(header.as_slice(), false).is_ok());
    assert!(packed::HeaderReader::verify(&[0; 208], false).is_err());
}
