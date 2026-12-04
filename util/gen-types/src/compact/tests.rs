use super::*;
use kryvon_hash::blake2b_256;

fn payment(inputs: usize, outputs: usize) -> packed::Transaction {
    let lock = packed::Script::new_builder()
        .code_hash(SQISIGN_LOCK_CODE_HASH)
        .args(molecule::bytes::Bytes::from(vec![7; 32]).pack())
        .build();
    let raw = packed::RawTransaction::new_builder()
        .inputs(
            (0..inputs)
                .map(|index| {
                    let mut hash = [0; 32];
                    hash[..4].copy_from_slice(&u32::try_from(index).unwrap().to_le_bytes());
                    packed::CellInput::new(packed::OutPoint::new(hash.pack(), 254), 0)
                })
                .collect::<packed::CellInputVec>(),
        )
        .outputs(
            (0..outputs)
                .map(|_| {
                    packed::CellOutput::new_builder()
                        .capacity(123u64)
                        .lock(lock.clone())
                        .build()
                })
                .collect::<packed::CellOutputVec>(),
        )
        .outputs_data(
            (0..outputs)
                .map(|_| packed::Bytes::default())
                .collect::<packed::BytesVec>(),
        )
        .build();
    let witness = packed::WitnessArgs::new_builder()
        .lock(Some(molecule::bytes::Bytes::from(vec![9; SQISIGN_PROOF_BYTES])).pack())
        .build()
        .as_bytes()
        .pack();
    packed::Transaction::new_builder()
        .raw(raw)
        .witnesses(vec![witness].pack())
        .build()
}

#[test]
fn exact_sizes_bytes_hashes_and_container_roundtrip() {
    for (inputs, outputs, size) in [(1, 1, 359), (1, 2, 399), (2, 1, 392), (255, 255, 18901)] {
        let tx = payment(inputs, outputs);
        let body = tx.raw().compact_body().unwrap();
        assert_eq!(tx.as_slice().len(), size);
        assert_eq!(tx.serialized_size_in_block(), size + 4);
        assert_eq!(&body[..3], &[1, inputs as u8, outputs as u8]);
        assert_eq!(&body[3..35], &[0; 32]);
        assert_eq!(body[35], 254);
        assert_eq!(
            &body[3 + 33 * inputs..11 + 33 * inputs],
            &123u64.to_le_bytes()
        );
        assert_eq!(tx.calc_tx_hash().as_slice(), blake2b_256(&body));
        assert_eq!(
            tx.calc_witness_hash().as_slice(),
            blake2b_256(tx.as_slice())
        );
        let parsed = packed::Transaction::from_slice(tx.as_slice()).unwrap();
        assert_eq!(parsed.raw().as_slice(), tx.raw().as_slice());
        assert_eq!(parsed.witnesses().as_slice(), tx.witnesses().as_slice());
        assert_eq!(
            parsed.clone().as_builder().build().as_slice(),
            tx.as_slice()
        );
        let block = packed::Block::new_builder()
            .transactions(vec![tx].pack())
            .build();
        let block = packed::Block::from_slice(block.as_slice()).unwrap();
        assert_eq!(
            block.transactions().get(0).unwrap().as_slice(),
            parsed.as_slice()
        );
    }
}

#[test]
fn wide_counts_roundtrip_with_canonical_bytes_and_hashes() {
    for (inputs, outputs, size) in [(256, 1, 9548), (1, 256, 10568), (300, 300, 23092)] {
        let tx = payment(inputs, outputs);
        let mut body = vec![2];
        body.extend_from_slice(&(inputs as u32).to_le_bytes());
        body.extend_from_slice(&(outputs as u32).to_le_bytes());
        for index in 0..inputs as u32 {
            body.extend_from_slice(&index.to_le_bytes());
            body.extend_from_slice(&[0; 28]);
            body.extend_from_slice(&254u32.to_le_bytes());
        }
        for _ in 0..outputs {
            body.extend_from_slice(&123u64.to_le_bytes());
            body.extend_from_slice(&[7; 32]);
        }
        assert!(tx.is_compact_payment());
        assert_eq!(tx.raw().compact_body().unwrap(), body);
        assert_eq!(tx.as_slice().len(), size);
        assert_eq!(tx.serialized_size_in_block(), size + 4);
        assert_eq!(&tx.as_slice()[..body.len()], body);
        assert_eq!(&tx.as_slice()[body.len()..], &[9; SQISIGN_PROOF_BYTES]);
        assert_eq!(tx.calc_tx_hash().as_slice(), blake2b_256(&body));
        assert_eq!(tx.raw().calc_tx_hash(), tx.calc_tx_hash());
        assert_eq!(
            tx.calc_witness_hash().as_slice(),
            blake2b_256(tx.as_slice())
        );
        let block = packed::Block::new_builder()
            .transactions(vec![tx.clone()].pack())
            .build();
        let block = packed::Block::from_slice(block.as_slice()).unwrap();
        let parsed = block.transactions().get(0).unwrap();
        assert_eq!(parsed.as_slice(), tx.as_slice());
        assert_eq!(parsed.raw().as_slice(), tx.raw().as_slice());
        assert_eq!(parsed.witnesses().as_slice(), tx.witnesses().as_slice());
        assert_eq!(parsed.as_builder().build().as_slice(), tx.as_slice());
    }
}

#[test]
fn wide_output_indices_can_be_spent() {
    let parent = payment(1, 257);
    let tx = payment(1, 1);
    for (index, tag) in [(254, 1), (255, 2), (256, 2), (u32::MAX - 1, 2)] {
        let raw = tx
            .raw()
            .as_builder()
            .inputs(
                vec![packed::CellInput::new(
                    packed::OutPoint::new(parent.calc_tx_hash(), index),
                    0,
                )]
                .pack(),
            )
            .build();
        let spending = tx.clone().as_builder().raw(raw.clone()).build();
        assert_eq!(spending.as_slice()[0], tag);
        let parsed = packed::Transaction::from_slice(spending.as_slice()).unwrap();
        assert_eq!(parsed.raw().as_slice(), raw.as_slice());
        assert_eq!(parsed.calc_tx_hash(), raw.calc_tx_hash());
    }
}

#[test]
fn malformed_or_noncanonical_wide_payments_fail() {
    let tx = payment(256, 1);
    let bytes = tx.as_slice();
    let body_len = 9 + 36 * 256 + 40;
    for cut in [0, 1, 8, 9, body_len - 1, bytes.len() - 1] {
        assert!(packed::Transaction::from_slice(&bytes[..cut]).is_err());
    }
    for field in [1, 5] {
        for invalid_count in [0u32, u32::MAX] {
            let mut bad = bytes.to_vec();
            bad[field..field + 4].copy_from_slice(&invalid_count.to_le_bytes());
            assert!(packed::Transaction::from_slice(&bad).is_err());
        }
    }
    let mut bad = bytes.to_vec();
    bad.copy_within(9..45, 45);
    assert!(packed::Transaction::from_slice(&bad).is_err());

    let mut bad = bytes.to_vec();
    bad[41..45].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(packed::Transaction::from_slice(&bad).is_err());

    let small = payment(1, 1);
    let mut bad = vec![2, 1, 0, 0, 0, 1, 0, 0, 0];
    bad.extend_from_slice(&small.as_slice()[3..36]);
    bad.extend_from_slice(&[0; 3]);
    bad.extend_from_slice(&small.as_slice()[36..]);
    assert!(packed::Transaction::from_slice(&bad).is_err());
    assert!(packed::Transaction::from_compatible_slice(&bad).is_err());
    bad[41] = 255;
    assert!(packed::Transaction::from_slice(&bad).is_ok());
    bad.extend_from_slice(&[0; SQISIGN_PROOF_BYTES]);
    assert!(packed::Transaction::from_slice(&bad).is_err());
}

#[test]
fn unsupported_fields_cannot_use_an_alternate_ordinary_encoding() {
    let tx = payment(1, 2);
    let raw = tx.raw();
    let input = raw.inputs().get(0).unwrap();
    let output = raw.outputs().get(0).unwrap();
    let bad = [
        raw.clone().as_builder().version(1u32).build(),
        raw.clone()
            .as_builder()
            .inputs(vec![input.clone().as_builder().since(1u64).build()].pack())
            .build(),
        raw.clone()
            .as_builder()
            .inputs(
                vec![packed::CellInput::new(
                    packed::OutPoint::new([1; 32].pack(), u32::MAX),
                    0,
                )]
                .pack(),
            )
            .build(),
        raw.clone()
            .as_builder()
            .header_deps(vec![[1; 32].pack()].pack())
            .build(),
        raw.clone()
            .as_builder()
            .cell_deps(vec![packed::CellDep::default()].pack())
            .build(),
        raw.clone()
            .as_builder()
            .outputs_data(
                vec![
                    molecule::bytes::Bytes::from_static(b"data").pack(),
                    packed::Bytes::default(),
                ]
                .pack(),
            )
            .build(),
        raw.clone()
            .as_builder()
            .outputs(
                vec![output
                    .as_builder()
                    .type_(Some(packed::Script::default()))
                    .build()]
                .pack(),
            )
            .build(),
        payment(0, 2).raw(),
        payment(1, 0).raw(),
    ];
    for raw in bad {
        let bad = tx.clone().as_builder().raw(raw).build();
        assert!(!bad.is_compact_payment());
        let internal = packed::Transaction::new_unchecked(bad.as_bytes());
        assert_eq!(internal.raw().as_slice(), bad.raw().as_slice());
        assert_eq!(internal.witnesses().as_slice(), bad.witnesses().as_slice());
        assert!(packed::Transaction::from_slice(bad.as_slice()).is_err());
        assert!(packed::Transaction::from_compatible_slice(bad.as_slice()).is_err());
    }
    let args = packed::WitnessArgs::new_builder()
        .input_type(Some(molecule::bytes::Bytes::from_static(b"extra")).pack())
        .build();
    let bad = tx
        .as_builder()
        .witnesses(vec![args.as_bytes().pack()].pack())
        .build();
    assert!(packed::Transaction::from_slice(bad.as_slice()).is_err());
}

#[test]
fn untrusted_truncation_trailing_version_indices_and_duplicates_fail() {
    let tx = payment(1, 2);
    for cut in 0..399 {
        // A complete raw body is valid for wallet construction; auth rejects its missing proof.
        if cut != 116 {
            assert!(
                packed::Transaction::from_slice(&tx.as_slice()[..cut]).is_err(),
                "cut {cut}"
            );
        }
    }
    for version in [0, 3, 255] {
        let mut bad = tx.as_slice().to_vec();
        bad[0] = version;
        assert!(packed::Transaction::from_slice(&bad).is_err());
    }
    for field in [1, 2] {
        let mut bad = tx.as_slice().to_vec();
        bad[field] = 0;
        assert!(packed::Transaction::from_slice(&bad).is_err());
    }
    let mut bad = tx.as_slice().to_vec();
    bad[35] = 255;
    assert!(packed::Transaction::from_slice(&bad).is_err());
    let mut bad = tx.as_slice().to_vec();
    bad.push(0);
    assert!(packed::Transaction::from_slice(&bad).is_err());
    bad.extend_from_slice(&vec![0; SQISIGN_PROOF_BYTES - 1]);
    assert!(packed::Transaction::from_slice(&bad).is_err());
    let tx = payment(2, 1);
    let mut bad = tx.as_slice().to_vec();
    bad.copy_within(3..36, 36);
    assert!(packed::Transaction::from_slice(&bad).is_err());
    // Mutation/fuzz smoke: verification must not panic before rejecting malformed bytes.
    for length in 0..1000 {
        let bad = vec![length as u8; length];
        let _ = packed::Transaction::from_slice(&bad);
    }
}

#[test]
fn cellbase_has_a_separate_canonical_tag() {
    let tx = payment(1, 2);
    let raw = tx
        .raw()
        .as_builder()
        .inputs(vec![packed::CellInput::new_cellbase_input(1)].pack())
        .build();
    let tx = tx.as_builder().raw(raw).build();
    assert_eq!(tx.as_slice()[0], 0);
    let parsed = packed::Transaction::from_slice(tx.as_slice()).unwrap();
    assert_eq!(parsed.raw().as_slice(), tx.raw().as_slice());
    assert_eq!(
        parsed.clone().as_builder().build().as_slice(),
        tx.as_slice()
    );
}
