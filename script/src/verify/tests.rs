use super::*;
use kryvon_chain_spec::consensus::ConsensusBuilder;
use kryvon_crypto::{sqisign::Sqisign, transaction::SQISIGN_VERIFY_CYCLES};
use kryvon_hash::sha3_256;
use kryvon_types::{bytes::Bytes, core::cell::CellMetaBuilder, packed::OutPoint};

#[derive(Clone)]
struct Loader;
impl CellDataProvider for Loader {
    fn get_cell_data(&self, _: &OutPoint) -> Option<Bytes> {
        None
    }
    fn get_cell_data_hash(&self, _: &OutPoint) -> Option<Byte32> {
        None
    }
}

fn fixture() -> TransactionScriptsVerifier<Loader> {
    let sqisign = Sqisign::new();
    let keys = [sqisign.keypair().unwrap(), sqisign.keypair().unwrap()];
    let outputs: Vec<_> = [0, 1, 0]
        .into_iter()
        .map(|owner| {
            packed::CellOutput::new_builder()
                .capacity(100_000_000_000u64)
                .lock(
                    packed::Script::new_builder()
                        .code_hash(SQISIGN_LOCK_CODE_HASH.pack())
                        .hash_type(ScriptHashType::Data)
                        .args(Bytes::copy_from_slice(&sha3_256(keys[owner].public)).pack())
                        .build(),
                )
                .build()
        })
        .collect();
    let inputs: Vec<_> = (0..3u32)
        .map(|index| packed::CellInput::new(OutPoint::new([index as u8 + 1; 32].pack(), index), 0))
        .collect();
    let resolved: packed::ResolvedInputVec = outputs
        .iter()
        .map(|output| {
            packed::ResolvedInput::new_builder()
                .output(output.clone())
                .data(Bytes::new().pack())
                .build()
        })
        .collect();
    let tx = packed::Transaction::new_builder()
        .raw(
            packed::RawTransaction::new_builder()
                .inputs(inputs.clone().pack())
                .outputs(vec![outputs[0].clone()].pack())
                .outputs_data(vec![Bytes::new()].pack())
                .build(),
        )
        .build();
    let consensus = Arc::new(ConsensusBuilder::default().build());
    let genesis = consensus.genesis_hash();
    let code = SQISIGN_LOCK_CODE_HASH.pack();
    let auth = SqisignAuthorization {
        genesis_hash: &genesis,
        code_hash: &code,
        hash_type: ScriptHashType::Data,
    };
    let tx = auth
        .prepare_witnesses(&tx, &resolved, &[&keys[0].public, &keys[1].public])
        .unwrap();
    let tx = auth
        .sign_group(&tx, &resolved, 0, &keys[0].private)
        .unwrap();
    let tx = auth
        .sign_group(&tx, &resolved, 1, &keys[1].private)
        .unwrap();
    let cells = outputs
        .into_iter()
        .zip(inputs)
        .map(|(output, input)| {
            CellMetaBuilder::from_cell_output(output, Bytes::new())
                .out_point(input.previous_output())
                .build()
        })
        .collect();
    let env = Arc::new(TxVerifyEnv::new_submit(&consensus.genesis_block().header()));
    TransactionScriptsVerifier::new(
        Arc::new(ResolvedTransaction {
            transaction: tx.into_view(),
            resolved_inputs: cells,
            resolved_cell_deps: vec![],
            resolved_dep_groups: vec![],
        }),
        Loader,
        consensus,
        env,
    )
}

#[test]
fn native_groups_and_exact_budget() {
    let verifier = fixture();
    let cost = 2 * SQISIGN_VERIFY_CYCLES;
    assert_eq!(verifier.verify(cost).unwrap(), cost);
    assert!(
        verifier
            .verify(cost - 1)
            .unwrap_err()
            .to_string()
            .contains("ExceededMaximumCycles")
    );
    assert!(verifier.verify(0).is_err());
}

#[test]
fn tampering_and_cross_genesis_replay_fail() {
    let mut verifier = fixture();
    let tx = verifier.rtx.transaction.data();
    let first = tx.witnesses().get(0).unwrap();
    let mut bytes = first.raw_data().to_vec();
    *bytes.last_mut().unwrap() ^= 1;
    let mut witnesses: Vec<_> = tx.witnesses().into_iter().collect();
    witnesses[0] = Bytes::from(bytes).pack();
    let mut rtx = (*verifier.rtx).clone();
    rtx.transaction = tx
        .as_builder()
        .witnesses(witnesses.pack())
        .build()
        .into_view();
    verifier.rtx = Arc::new(rtx);
    assert!(verifier.verify(u64::MAX).is_err());
    let mut verifier = fixture();
    verifier.genesis_hash = [9; 32].pack();
    assert!(verifier.verify(u64::MAX).is_err());
}

#[test]
fn programmable_outputs_and_missing_resolution_fail() {
    let mut verifier = fixture();
    let mut rtx = (*verifier.rtx).clone();
    let output = rtx
        .transaction
        .outputs()
        .get(0)
        .unwrap()
        .as_builder()
        .type_(Some(packed::Script::default()))
        .build();
    rtx.transaction = rtx
        .transaction
        .as_advanced_builder()
        .set_outputs(vec![output])
        .build();
    verifier.rtx = Arc::new(rtx);
    assert!(verifier.verify(u64::MAX).is_err());
    let mut verifier = fixture();
    let mut rtx = (*verifier.rtx).clone();
    rtx.resolved_inputs[0].mem_cell_data = None;
    verifier.rtx = Arc::new(rtx);
    assert!(verifier.verify(u64::MAX).is_err());
    let mut rtx = (*verifier.rtx).clone();
    rtx.resolved_inputs.pop();
    verifier.rtx = Arc::new(rtx);
    assert!(verifier.verify(u64::MAX).is_err());
}

#[test]
fn nonempty_cell_data_is_rejected_before_loading() {
    let mut verifier = fixture();
    let mut rtx = (*verifier.rtx).clone();
    rtx.resolved_inputs[0].data_bytes = u64::MAX;
    rtx.resolved_inputs[0].mem_cell_data = None;
    verifier.rtx = Arc::new(rtx);
    assert!(
        verifier
            .verify(u64::MAX)
            .unwrap_err()
            .to_string()
            .contains("empty cell data")
    );
    let mut verifier = fixture();
    let mut rtx = (*verifier.rtx).clone();
    rtx.transaction = rtx
        .transaction
        .as_advanced_builder()
        .set_outputs_data(vec![Bytes::from_static(b"forbidden").pack()])
        .build();
    verifier.rtx = Arc::new(rtx);
    assert!(verifier.verify(u64::MAX).is_err());
}

#[tokio::test]
async fn signals_stop_suspend_resume_and_close() {
    let verifier = fixture();
    let (tx, mut rx) = tokio::sync::watch::channel(ChunkCommand::Stop);
    assert!(
        verifier
            .resumable_verify_with_signal(u64::MAX, &mut rx)
            .await
            .is_err()
    );
    tx.send(ChunkCommand::Suspend).unwrap();
    let task = tokio::spawn(async move {
        verifier
            .resumable_verify_with_signal(u64::MAX, &mut rx)
            .await
    });
    tokio::task::yield_now().await;
    assert!(!task.is_finished());
    tx.send(ChunkCommand::Resume).unwrap();
    assert_eq!(task.await.unwrap().unwrap(), 2 * SQISIGN_VERIFY_CYCLES);
    let (tx, mut rx) = tokio::sync::watch::channel(ChunkCommand::Suspend);
    drop(tx);
    assert!(wait_for_resume(&mut rx).await.is_err());
}
