use super::*;
use crate::sqisign::{KeyPair, SIGNATURE_BYTES};
use proptest::prelude::*;

#[test]
fn native_identity_and_output_policy() {
    assert_eq!(LOCK_WITNESS_BYTES, PUBLIC_KEY_BYTES + SIGNATURE_BYTES);
    assert_eq!(
        SQISIGN_LOCK_CODE_HASH,
        sha3_256(b"KRYVON-NATIVE-SQISIGN-V1")
    );
    let lock = packed::Script::new_builder()
        .code_hash(SQISIGN_LOCK_CODE_HASH.pack())
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(vec![0; 32]).pack())
        .build();
    let output = packed::CellOutput::new_builder().lock(lock.clone()).build();
    assert!(validate_payment_output(&output).is_ok());
    for size in [0, 20, 31, 33] {
        let bad = lock
            .clone()
            .as_builder()
            .args(Bytes::from(vec![0; size]).pack())
            .build();
        assert!(validate_payment_output(&output.clone().as_builder().lock(bad).build()).is_err());
    }
    for kind in [
        ScriptHashType::Type,
        ScriptHashType::Data1,
        ScriptHashType::Data2,
    ] {
        let bad = lock.clone().as_builder().hash_type(kind).build();
        assert!(validate_payment_output(&output.clone().as_builder().lock(bad).build()).is_err());
    }
    let bad = lock.clone().as_builder().code_hash([1; 32].pack()).build();
    assert!(validate_payment_output(&output.clone().as_builder().lock(bad).build()).is_err());
    assert!(validate_payment_output(&output.as_builder().type_(Some(lock)).build()).is_err());
}

#[test]
fn native_payment_data_and_malformed_encodings_fail() {
    let lock = packed::Script::new_builder()
        .code_hash(SQISIGN_LOCK_CODE_HASH.pack())
        .hash_type(ScriptHashType::Data)
        .args(Bytes::from(vec![0; 32]).pack())
        .build();
    let raw = packed::RawTransaction::new_builder()
        .inputs(
            vec![packed::CellInput::new(
                packed::OutPoint::new([1; 32].pack(), 0),
                0,
            )]
            .pack(),
        )
        .outputs(vec![packed::CellOutput::new_builder().lock(lock).build()].pack())
        .outputs_data(vec![Bytes::new()].pack())
        .build();
    let tx = packed::Transaction::new_builder().raw(raw.clone()).build();
    assert!(validate_payment_outputs(&tx).is_ok());
    for data in [vec![], vec![Bytes::from_static(b"x")]] {
        let tx = tx
            .clone()
            .as_builder()
            .raw(raw.clone().as_builder().outputs_data(data.pack()).build())
            .build();
        assert!(validate_payment_outputs(&tx).is_err());
    }
    assert!(
        validate_payment_outputs(&packed::Transaction::new_unchecked(Bytes::from_static(
            b"bad"
        )))
        .is_err()
    );
    assert!(
        validate_payment_output(&packed::CellOutput::new_unchecked(Bytes::from_static(
            b"bad"
        )))
        .is_err()
    );
}

#[test]
fn group_budget_is_checked_before_signatures() {
    let fixture = Fixture::new();
    let limit = 2 * SQISIGN_VERIFY_CYCLES;
    let error = fixture
        .auth()
        .verify_with_limit(&fixture.tx, &fixture.resolved, limit - 1)
        .unwrap_err();
    assert!(error.starts_with("ExceededMaximumCycles:"));
    assert!(
        fixture
            .auth()
            .verify_with_limit(&fixture.tx, &fixture.resolved, limit)
            .is_err()
    );
    let signed = fixture.signed();
    assert_eq!(
        fixture
            .auth()
            .verify_with_limit(&signed, &fixture.resolved, limit)
            .unwrap(),
        limit
    );
    assert_eq!(
        fixture
            .auth()
            .verify_with_limit(&signed, &fixture.resolved, u64::MAX)
            .unwrap(),
        limit
    );
    assert!(
        fixture
            .auth()
            .verify_with_limit(&signed, &fixture.resolved, 0)
            .is_err()
    );
}

#[test]
fn sign_and_verify_payment_above_byte_counts() {
    let fixture = Fixture::new();
    let input = fixture.resolved.get(0).unwrap();
    let parent = fixture.tx.calc_tx_hash();
    let outpoints = (0..257u32)
        .map(|index| packed::CellInput::new(packed::OutPoint::new(parent.clone(), index), 0));
    let output = input.output();
    let raw = packed::RawTransaction::new_builder()
        .inputs(outpoints.collect::<packed::CellInputVec>())
        .outputs(vec![output; 257].pack())
        .outputs_data(vec![Bytes::new(); 257].pack())
        .build();
    let tx = packed::Transaction::new_builder().raw(raw).build();
    let resolved = (0..257).map(|_| input.clone()).collect();
    let auth = fixture.auth();
    let prepared = auth
        .prepare_witnesses(&tx, &resolved, &[&fixture.keys[0].public])
        .unwrap();
    let signed = auth
        .sign_group(&prepared, &resolved, 0, &fixture.keys[0].private)
        .unwrap();
    let decoded = packed::Transaction::from_slice(signed.as_slice()).unwrap();
    assert_eq!(decoded.raw().inputs().len(), 257);
    assert_eq!(decoded.raw().outputs().len(), 257);
    assert_eq!(decoded.calc_tx_hash(), tx.calc_tx_hash());
    assert_eq!(
        auth.verify_with_limit(&decoded, &resolved, SQISIGN_VERIFY_CYCLES)
            .unwrap(),
        SQISIGN_VERIFY_CYCLES
    );
}

struct Fixture {
    genesis: packed::Byte32,
    code: packed::Byte32,
    tx: packed::Transaction,
    resolved: packed::ResolvedInputVec,
    keys: [KeyPair; 2],
}

impl Fixture {
    fn new() -> Self {
        let sqisign = Sqisign::new();
        let keys = [sqisign.keypair().unwrap(), sqisign.keypair().unwrap()];
        let code: packed::Byte32 = SQISIGN_LOCK_CODE_HASH.pack();
        let locks: Vec<_> = keys
            .iter()
            .map(|key| {
                packed::Script::new_builder()
                    .code_hash(code.clone())
                    .hash_type(ScriptHashType::Data)
                    .args(Bytes::copy_from_slice(&sha3_256(key.public)).pack())
                    .build()
            })
            .collect();
        let resolved: packed::ResolvedInputVec = [0, 1, 0]
            .into_iter()
            .enumerate()
            .map(|(index, owner)| {
                packed::ResolvedInput::new_builder()
                    .output(
                        packed::CellOutput::new_builder()
                            .capacity(10_000u64 + index as u64)
                            .lock(locks[owner].clone())
                            .build(),
                    )
                    .data(Bytes::new().pack())
                    .build()
            })
            .collect();
        let inputs: Vec<_> = (0..3u32)
            .map(|index| {
                packed::CellInput::new_builder()
                    .previous_output(
                        packed::OutPoint::new_builder()
                            .tx_hash([index as u8 + 1; 32].pack())
                            .index(index)
                            .build(),
                    )
                    .build()
            })
            .collect();
        let tx = packed::Transaction::new_builder()
            .raw(
                packed::RawTransaction::new_builder()
                    .inputs(inputs.pack())
                    .outputs(vec![resolved.get(0).unwrap().output()].pack())
                    .outputs_data(vec![Bytes::new()].pack())
                    .build(),
            )
            .build();
        let mut fixture = Self {
            genesis: [0x11; 32].pack(),
            code,
            tx,
            resolved,
            keys,
        };
        fixture.tx = fixture
            .auth()
            .prepare_witnesses(
                &fixture.tx,
                &fixture.resolved,
                &[&fixture.keys[0].public, &fixture.keys[1].public],
            )
            .unwrap();
        fixture
    }

    fn auth(&self) -> SqisignAuthorization<'_> {
        SqisignAuthorization {
            genesis_hash: &self.genesis,
            code_hash: &self.code,
            hash_type: ScriptHashType::Data,
        }
    }

    fn signed(&self) -> packed::Transaction {
        let tx = self
            .auth()
            .sign_group(&self.tx, &self.resolved, 0, &self.keys[0].private)
            .unwrap();
        self.auth()
            .sign_group(&tx, &self.resolved, 1, &self.keys[1].private)
            .unwrap()
    }
}

fn replace_witness(
    tx: &packed::Transaction,
    index: usize,
    witness: packed::Bytes,
) -> packed::Transaction {
    let mut witnesses: Vec<_> = tx.witnesses().into_iter().collect();
    witnesses[index] = witness;
    tx.clone().as_builder().witnesses(witnesses.pack()).build()
}

fn decode_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
        .collect()
}

#[test]
fn independent_molecule_and_sha3_vector() {
    let fields: Vec<_> = include_str!("../../testdata/sqisign-signing-context.txt")
        .lines()
        .map(|line| decode_hex(line.split_once(" = ").unwrap().1))
        .collect();
    let tx = packed::Transaction::from_slice(&fields[0]).unwrap();
    let resolved = packed::ResolvedInputVec::from_slice(&fields[1]).unwrap();
    let genesis = [0x11; 32].pack();
    let code = SQISIGN_LOCK_CODE_HASH.pack();
    let auth = SqisignAuthorization {
        genesis_hash: &genesis,
        code_hash: &code,
        hash_type: ScriptHashType::Data,
    };
    let context = auth.signing_context(&tx, &resolved, 0).unwrap();
    assert_eq!(context.as_slice(), fields[2]);
    assert_eq!(
        auth.signing_digest(&tx, &resolved, 0).unwrap().as_slice(),
        fields[3]
    );
    assert_eq!(sha3_256(context.as_slice()).as_slice(), fields[3]);
    assert_eq!(tx.calc_tx_hash().as_slice(), fields[4]);
    assert_eq!(tx.calc_witness_hash().as_slice(), fields[5]);
    packed::SigningContextReader::verify(context.as_slice(), false).unwrap();
    for cut in 0..context.total_size() {
        assert!(packed::SigningContext::from_slice(&context.as_slice()[..cut]).is_err());
    }
}

#[test]
fn compact_groups_bind_complete_context() {
    let fixture = Fixture::new();
    let auth = fixture.auth();
    let before = auth
        .signing_digest(&fixture.tx, &fixture.resolved, 0)
        .unwrap();
    let tx = fixture.signed();
    auth.verify(&tx, &fixture.resolved).unwrap();
    assert_eq!(
        before,
        auth.signing_digest(&tx, &fixture.resolved, 0).unwrap()
    );
    assert_ne!(
        before,
        auth.signing_digest(&tx, &fixture.resolved, 1).unwrap()
    );
    let context = auth.signing_context(&tx, &fixture.resolved, 0).unwrap();
    assert_eq!(context.domain().raw_data().as_ref(), SIGNING_DOMAIN);
    assert_eq!(
        context
            .group_indices()
            .into_iter()
            .map(|index| index.unpack())
            .collect::<Vec<u32>>(),
        [0, 2]
    );
    for index in [0, 1] {
        let args = witness_args(&context.normalized_witnesses().get(index).unwrap()).unwrap();
        let lock = args.lock().to_opt().unwrap().raw_data();
        assert_eq!(lock.len(), LOCK_WITNESS_BYTES);
        assert_eq!(&lock[PUBLIC_KEY_BYTES..], &[0; SIGNATURE_BYTES]);
    }
    assert_eq!(tx.witnesses().len(), 2);
    assert_eq!(
        context.raw().raw_data().as_ref(),
        tx.raw().compact_body().unwrap()
    );
    assert!(auth.verify(&fixture.tx, &fixture.resolved).is_err());
    assert!(
        auth.sign_group(&fixture.tx, &fixture.resolved, 2, &fixture.keys[0].private)
            .is_err()
    );
    assert!(
        auth.sign_group(&fixture.tx, &fixture.resolved, 0, &fixture.keys[1].private)
            .is_err()
    );
}

#[test]
fn changing_a_signature_does_not_change_txid_or_other_group_digest() {
    let fixture = Fixture::new();
    let tx = fixture.signed();
    let args = witness_args(&tx.witnesses().get(1).unwrap()).unwrap();
    let mut payload = args.lock().to_opt().unwrap().raw_data().to_vec();
    payload[PUBLIC_KEY_BYTES] ^= 1;
    let altered = replace_witness(
        &tx,
        1,
        args.as_builder()
            .lock(Some(Bytes::from(payload)).pack())
            .build()
            .as_bytes()
            .pack(),
    );
    assert_eq!(tx.calc_tx_hash(), altered.calc_tx_hash());
    assert_ne!(tx.calc_witness_hash(), altered.calc_witness_hash());
    assert_eq!(
        fixture
            .auth()
            .signing_digest(&tx, &fixture.resolved, 0)
            .unwrap(),
        fixture
            .auth()
            .signing_digest(&altered, &fixture.resolved, 0)
            .unwrap()
    );
    assert!(fixture.auth().verify(&altered, &fixture.resolved).is_err());
}

#[test]
fn proof_order_uses_group_order_even_when_first_input_is_two() {
    let fixture = Fixture::new();
    let mut cells: Vec<_> = fixture.resolved.clone().into_iter().collect();
    cells.swap(1, 2);
    let resolved: packed::ResolvedInputVec = cells.into();
    let auth = fixture.auth();
    let tx = auth
        .prepare_witnesses(
            &fixture.tx,
            &resolved,
            &[&fixture.keys[0].public, &fixture.keys[1].public],
        )
        .unwrap();
    let tx = auth
        .sign_group(&tx, &resolved, 0, &fixture.keys[0].private)
        .unwrap();
    let tx = auth
        .sign_group(&tx, &resolved, 2, &fixture.keys[1].private)
        .unwrap();
    auth.verify(&tx, &resolved).unwrap();
    assert_eq!(tx.witnesses().len(), 2);
    assert!(
        auth.sign_group(&tx, &resolved, 1, &fixture.keys[1].private)
            .is_err()
    );
    let mut witnesses: Vec<_> = tx.witnesses().into_iter().collect();
    witnesses.swap(0, 1);
    assert!(
        auth.verify(
            &tx.as_builder().witnesses(witnesses.pack()).build(),
            &resolved
        )
        .is_err()
    );
}

#[test]
fn v1_signature_cannot_authorize_v2_payment() {
    let fixture = Fixture::new();
    let tx = fixture.signed();
    let context = fixture
        .auth()
        .signing_context(&tx, &fixture.resolved, 0)
        .unwrap()
        .as_builder()
        .domain(Bytes::from_static(b"KRYVON-TX-SQISIGN-V1").pack())
        .build();
    let signature = Sqisign::new()
        .sign(&sha3_256(context.as_slice()), &fixture.keys[0].private)
        .unwrap();
    let args = witness_args(&tx.witnesses().get(0).unwrap()).unwrap();
    let mut payload = args.lock().to_opt().unwrap().raw_data().to_vec();
    payload[PUBLIC_KEY_BYTES..].copy_from_slice(&signature);
    let witness = args
        .as_builder()
        .lock(Some(Bytes::from(payload)).pack())
        .build()
        .as_bytes()
        .pack();
    assert!(
        fixture
            .auth()
            .verify(&replace_witness(&tx, 0, witness), &fixture.resolved)
            .is_err()
    );
}

#[test]
fn replay_and_transaction_or_cell_tampering_fail() {
    let fixture = Fixture::new();
    let tx = fixture.signed();
    let auth = fixture.auth();
    let other_genesis = [0x12; 32].pack();
    assert!(
        SqisignAuthorization {
            genesis_hash: &other_genesis,
            ..auth
        }
        .verify(&tx, &fixture.resolved)
        .is_err()
    );
    let changed_raw = tx
        .clone()
        .as_builder()
        .raw(tx.raw().as_builder().version(1u32).build())
        .build();
    assert!(
        fixture
            .auth()
            .verify(&changed_raw, &fixture.resolved)
            .is_err()
    );
    let mut outputs: Vec<_> = tx.raw().outputs().into_iter().collect();
    outputs[0] = outputs[0].clone().as_builder().capacity(u64::MAX).build();
    let altered = tx
        .clone()
        .as_builder()
        .raw(tx.raw().as_builder().outputs(outputs.pack()).build())
        .build();
    assert!(fixture.auth().verify(&altered, &fixture.resolved).is_err());
    let changed_data = tx
        .clone()
        .as_builder()
        .raw(
            tx.raw()
                .as_builder()
                .outputs_data(vec![Bytes::from_static(b"altered")].pack())
                .build(),
        )
        .build();
    assert!(
        fixture
            .auth()
            .verify(&changed_data, &fixture.resolved)
            .is_err()
    );
    let mut cells: Vec<_> = fixture.resolved.clone().into_iter().collect();
    cells[0] = cells[0]
        .clone()
        .as_builder()
        .data(Bytes::from_static(b"altered-input").pack())
        .build();
    assert!(fixture.auth().verify(&tx, &cells.into()).is_err());
    let mut cells: Vec<_> = fixture.resolved.clone().into_iter().collect();
    cells[0] = cells[0]
        .clone()
        .as_builder()
        .output(cells[0].output().as_builder().capacity(u64::MAX).build())
        .build();
    assert!(fixture.auth().verify(&tx, &cells.into()).is_err());
    let mut inputs: Vec<_> = tx.raw().inputs().into_iter().collect();
    inputs.swap(0, 2);
    let reordered = tx
        .clone()
        .as_builder()
        .raw(tx.raw().as_builder().inputs(inputs.pack()).build())
        .build();
    assert!(
        fixture
            .auth()
            .verify(&reordered, &fixture.resolved)
            .is_err()
    );
    let mut witnesses: Vec<_> = tx.witnesses().into_iter().collect();
    witnesses.push(Bytes::from_static(b"different-extra").pack());
    let changed_extra = tx.clone().as_builder().witnesses(witnesses.pack()).build();
    assert!(
        fixture
            .auth()
            .verify(&changed_extra, &fixture.resolved)
            .is_err()
    );
    let args = witness_args(&tx.witnesses().get(0).unwrap()).unwrap();
    for changed in [
        args.clone()
            .as_builder()
            .input_type(Some(Bytes::from_static(b"changed-type")).pack())
            .build(),
        args.as_builder()
            .output_type(Some(Bytes::from_static(b"changed-type")).pack())
            .build(),
    ] {
        assert!(
            fixture
                .auth()
                .verify(
                    &replace_witness(&tx, 0, changed.as_bytes().pack()),
                    &fixture.resolved
                )
                .is_err()
        );
    }
}

#[test]
fn malformed_witnesses_wrong_owners_and_mixed_schemes_fail() {
    let fixture = Fixture::new();
    let auth = fixture.auth();
    let tx = &fixture.tx;
    for bad in [
        Bytes::from_static(b"malformed").pack(),
        packed::Bytes::default(),
        packed::WitnessArgs::default().as_bytes().pack(),
    ] {
        assert!(
            auth.signing_digest(&replace_witness(tx, 0, bad), &fixture.resolved, 0)
                .is_err()
        );
    }
    let mut witnesses: Vec<_> = tx.witnesses().into_iter().collect();
    witnesses.push(tx.witnesses().get(0).unwrap());
    let repeated = tx.clone().as_builder().witnesses(witnesses.pack()).build();
    assert!(
        auth.signing_digest(&repeated, &fixture.resolved, 0)
            .is_err()
    );
    let without_witnesses = tx
        .clone()
        .as_builder()
        .witnesses(packed::BytesVec::default())
        .build();
    assert!(
        auth.signing_digest(&without_witnesses, &fixture.resolved, 0)
            .is_err()
    );
    assert!(auth.prepare_witnesses(tx, &fixture.resolved, &[]).is_err());
    assert!(
        auth.prepare_witnesses(tx, &fixture.resolved, &[&[0; 82], &fixture.keys[1].public])
            .is_err()
    );
    assert!(
        auth.prepare_witnesses(
            tx,
            &fixture.resolved,
            &[&fixture.keys[1].public, &fixture.keys[0].public]
        )
        .is_err()
    );
    assert!(
        auth.signing_digest(tx, &packed::ResolvedInputVec::default(), 0)
            .is_err()
    );
    assert!(
        auth.signing_digest(
            &packed::Transaction::default(),
            &packed::ResolvedInputVec::default(),
            0
        )
        .is_err()
    );
    let malformed_hash = packed::Byte32::new_unchecked(Bytes::from_static(b"short"));
    assert!(
        SqisignAuthorization {
            genesis_hash: &malformed_hash,
            ..fixture.auth()
        }
        .signing_digest(tx, &fixture.resolved, 0)
        .is_err()
    );
    assert!(
        SqisignAuthorization {
            code_hash: &malformed_hash,
            ..fixture.auth()
        }
        .signing_digest(tx, &fixture.resolved, 0)
        .is_err()
    );
    for (code, args) in [
        ([0x23; 32].pack(), vec![0; 32]),
        (fixture.code.clone(), vec![0; 20]),
    ] {
        let mut cells: Vec<_> = fixture.resolved.clone().into_iter().collect();
        let lock = cells[0]
            .output()
            .lock()
            .as_builder()
            .code_hash(code)
            .args(Bytes::from(args).pack())
            .build();
        cells[0] = cells[0]
            .clone()
            .as_builder()
            .output(cells[0].output().as_builder().lock(lock).build())
            .build();
        assert!(auth.signing_digest(tx, &cells.into(), 0).is_err());
    }
    for cut in 0..tx.total_size() {
        let malformed =
            packed::Transaction::new_unchecked(Bytes::copy_from_slice(&tx.as_slice()[..cut]));
        assert!(
            auth.signing_digest(&malformed, &fixture.resolved, 0)
                .is_err()
        );
    }
    for cut in 0..fixture.resolved.total_size() {
        let malformed = packed::ResolvedInputVec::new_unchecked(Bytes::copy_from_slice(
            &fixture.resolved.as_slice()[..cut],
        ));
        assert!(auth.signing_digest(tx, &malformed, 0).is_err());
    }
}

#[test]
fn molecule_size_boundaries_and_overflow() {
    assert_eq!(checked_size([0]).unwrap(), 0);
    assert_eq!(
        checked_size([u32::MAX as usize]).unwrap(),
        u32::MAX as usize
    );
    assert!(checked_size([u32::MAX as usize, 1]).is_err());
    assert!(checked_size([usize::MAX, 1]).is_err());
    assert!(checked_size([4, 16, 287, u32::MAX as usize - 300, 0]).is_err());
}

proptest! {
    #[test]
    fn incorrect_lock_payload_lengths_are_rejected(size in 0usize..600) {
        prop_assume!(size != LOCK_WITNESS_BYTES);
        let fixture = Fixture::new();
        let bad = packed::WitnessArgs::new_builder().lock(Some(Bytes::from(vec![0; size])).pack())
            .build().as_bytes().pack();
        prop_assert!(fixture.auth().signing_digest(&replace_witness(&fixture.tx, 0, bad), &fixture.resolved, 0).is_err());
    }
}
