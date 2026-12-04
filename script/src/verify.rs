use crate::{ChunkCommand, ScriptError, TxVerifyEnv};
use kryvon_chain_spec::consensus::Consensus;
use kryvon_crypto::transaction::{
    SQISIGN_LOCK_CODE_HASH, SqisignAuthorization, validate_payment_output, validate_payment_outputs,
};
use kryvon_error::Error;
use kryvon_traits::CellDataProvider;
use kryvon_types::{
    core::{Cycle, ScriptHashType, cell::ResolvedTransaction},
    packed::{self, Byte32},
    prelude::*,
};
use std::sync::Arc;

/// Native payment authorization. No transaction-supplied code is executed.
#[derive(Clone)]
pub struct TransactionScriptsVerifier<DL> {
    rtx: Arc<ResolvedTransaction>,
    data_loader: DL,
    genesis_hash: Byte32,
}

impl<DL: CellDataProvider> TransactionScriptsVerifier<DL> {
    pub fn new(
        rtx: Arc<ResolvedTransaction>,
        data_loader: DL,
        consensus: Arc<Consensus>,
        _tx_env: Arc<TxVerifyEnv>,
    ) -> Self {
        Self {
            rtx,
            data_loader,
            genesis_hash: consensus.genesis_hash(),
        }
    }

    pub fn verify(&self, max_cycles: Cycle) -> Result<Cycle, Error> {
        let fail = |message: String| ScriptError::Other(message).unknown_source();
        let tx = &self.rtx.transaction;
        if self.rtx.resolved_inputs.len() != tx.inputs().len() {
            return Err(fail("Resolved inputs must match every transaction input".into()).into());
        }
        validate_payment_outputs(&tx.data()).map_err(fail)?;
        let inputs = self
            .rtx
            .resolved_inputs
            .iter()
            .map(|cell| {
                validate_payment_output(&cell.cell_output)?;
                if cell.data_bytes != 0 {
                    return Err("Native payment inputs must have empty cell data".into());
                }
                let data = self
                    .data_loader
                    .load_cell_data(cell)
                    .ok_or("Missing resolved cell data")?;
                if !data.is_empty() {
                    return Err("Native payment inputs must have empty cell data".into());
                }
                Ok(packed::ResolvedInput::new_builder()
                    .output(cell.cell_output.clone())
                    .data(data.pack())
                    .build())
            })
            .collect::<Result<Vec<_>, String>>()
            .map_err(fail)?;
        let inputs: packed::ResolvedInputVec = inputs.into_iter().collect();
        let code_hash = SQISIGN_LOCK_CODE_HASH.pack();
        SqisignAuthorization {
            genesis_hash: &self.genesis_hash,
            code_hash: &code_hash,
            hash_type: ScriptHashType::Data,
        }
        .verify_with_limit(&tx.data(), &inputs, max_cycles)
        .map_err(|message| {
            if message.starts_with("ExceededMaximumCycles:") {
                ScriptError::ExceededMaximumCycles(max_cycles)
                    .unknown_source()
                    .into()
            } else {
                fail(message).into()
            }
        })
    }
}

impl<DL: CellDataProvider + Send + Sync + Clone + 'static> TransactionScriptsVerifier<DL> {
    /// Native calls finish within the deterministic group budget; admission honors pool signals.
    pub async fn resumable_verify_with_signal(
        &self,
        max_cycles: Cycle,
        command_rx: &mut tokio::sync::watch::Receiver<ChunkCommand>,
    ) -> Result<Cycle, Error> {
        wait_for_resume(command_rx).await?;
        let verifier = self.clone();
        let result = tokio::task::spawn_blocking(move || verifier.verify(max_cycles))
            .await
            .map_err(|error| ScriptError::Other(error.to_string()).unknown_source())?;
        wait_for_resume(command_rx).await?;
        result
    }
}

async fn wait_for_resume(
    commands: &mut tokio::sync::watch::Receiver<ChunkCommand>,
) -> Result<(), Error> {
    loop {
        match *commands.borrow_and_update() {
            ChunkCommand::Resume => return Ok(()),
            ChunkCommand::Stop => return Err(ScriptError::Interrupts.unknown_source().into()),
            ChunkCommand::Suspend => {}
        }
        commands
            .changed()
            .await
            .map_err(|_| ScriptError::Interrupts.unknown_source())?;
    }
}

#[cfg(test)]
mod tests;
