//! Whitepaper §7.1 authorization helpers; these do not perform node consensus validation.
//! Callers supply the pinned lock identity, genesis hash, and authoritative resolved cells.
//! Mixed authorization schemes are rejected until their normalization contract is specified.

use crate::sqisign::{PUBLIC_KEY_BYTES, PrivateKey, Sqisign};
use kryvon_gen_types::{bytes::Bytes, core::ScriptHashType, packed, prelude::*};
use kryvon_hash::sha3_256;
use std::{collections::BTreeMap, io};
use tiny_keccak::{Hasher, Sha3};

pub const SIGNING_DOMAIN: &[u8] = b"KRYVON-TX-SQISIGN-V2";
pub const LOCK_WITNESS_BYTES: usize = kryvon_gen_types::core::SQISIGN_PROOF_BYTES;
/// Approved development accounting charge per native authorization group.
pub const SQISIGN_VERIFY_CYCLES: u64 = 14_000_000;
pub use kryvon_gen_types::core::SQISIGN_LOCK_CODE_HASH;

/// Native payments cannot create or spend programmable locks or type scripts.
pub fn validate_payment_output(output: &packed::CellOutput) -> Result<(), String> {
    packed::CellOutputReader::verify(output.as_slice(), false)
        .map_err(|_| "Malformed payment output")?;
    let lock = output.lock();
    if lock.code_hash().as_slice() != SQISIGN_LOCK_CODE_HASH
        || u8::from(lock.hash_type()) != ScriptHashType::Data as u8
        || lock.args().len() != 32
        || output.type_().is_some()
    {
        return Err("Expected a native SQIsign payment output without a type script".into());
    }
    Ok(())
}

/// Validate the native payment fields before resolving cells or hashing signatures.
pub fn validate_payment_outputs(tx: &packed::Transaction) -> Result<(), String> {
    packed::TransactionReader::verify(tx.as_slice(), false)
        .map_err(|_| "Malformed payment transaction")?;
    let raw = tx.raw();
    if raw.outputs().len() != raw.outputs_data().len()
        || raw.outputs_data().into_iter().any(|data| !data.is_empty())
    {
        return Err("Every payment output must have an empty cell-data field".into());
    }
    for (index, output) in raw.outputs().into_iter().enumerate() {
        validate_payment_output(&output)
            .map_err(|error| format!("output index: {index}, error: {error}"))?;
    }
    Ok(())
}

pub struct SqisignAuthorization<'a> {
    pub genesis_hash: &'a packed::Byte32,
    pub code_hash: &'a packed::Byte32,
    pub hash_type: ScriptHashType,
}

impl SqisignAuthorization<'_> {
    fn groups(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
    ) -> Result<Vec<Vec<u32>>, String> {
        if self.genesis_hash.as_slice().len() != 32 || self.code_hash.as_slice().len() != 32 {
            return Err("Genesis and lock code hashes must contain 32 bytes".into());
        }
        checked_size([tx.as_slice().len()])?;
        checked_size([resolved.as_slice().len()])?;
        packed::TransactionReader::verify(tx.as_slice(), false)
            .map_err(|_| "Malformed transaction")?;
        packed::ResolvedInputVecReader::verify(resolved.as_slice(), false)
            .map_err(|_| "Malformed resolved inputs")?;
        if !tx.is_compact_payment() {
            return Err("Expected a compact native payment".into());
        }
        let inputs = tx.raw().inputs();
        if inputs.is_empty() || inputs.len() != resolved.len() {
            return Err("Resolved inputs must match every transaction input".into());
        }
        let mut groups = BTreeMap::<&[u8], Vec<u32>>::new();
        let resolved_reader = resolved.as_reader();
        for (index, input) in resolved_reader.iter().enumerate() {
            let lock = input.output().lock();
            if lock.code_hash().as_slice() != self.code_hash.as_slice()
                || u8::from(lock.hash_type()) != self.hash_type as u8
            {
                return Err("Mixed or unsupported authorization scheme".into());
            }
            validate_payment_output(&input.output().to_entity())?;
            if !input.data().is_empty() {
                return Err("Native input data must be empty".into());
            }
            if lock.args().len() != 32 {
                return Err("SQIsign lock arguments must contain 32 bytes".into());
            }
            groups
                .entry(lock.as_slice())
                .or_default()
                .push(u32::try_from(index).map_err(|_| "Input index exceeds Uint32")?);
        }
        let mut groups: Vec<_> = groups.into_values().collect();
        groups.sort_unstable_by_key(|group| group[0]);
        Ok(groups)
    }

    /// Exactly one proof per authoritative lock group, ordered by first input.
    pub fn prepare_witnesses(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
        public_keys: &[&[u8]],
    ) -> Result<packed::Transaction, String> {
        let groups = self.groups(tx, resolved)?;
        if groups.len() != public_keys.len() {
            return Err("Exactly one public key is required per lock group".into());
        }
        if !tx.witnesses().is_empty() && tx.witnesses().len() != groups.len() {
            return Err("Exactly one authorization proof is required per lock group".into());
        }
        let mut witnesses = Vec::with_capacity(groups.len());
        for (group, pk) in groups.iter().zip(public_keys) {
            self.check_public_key(resolved, group[0], pk)?;
            let mut payload = [0; LOCK_WITNESS_BYTES];
            payload[..PUBLIC_KEY_BYTES].copy_from_slice(pk);
            witnesses.push(
                packed::WitnessArgs::new_builder()
                    .lock(Some(Bytes::copy_from_slice(&payload)).pack())
                    .build()
                    .as_bytes()
                    .pack(),
            );
        }
        Ok(tx.clone().as_builder().witnesses(witnesses.pack()).build())
    }

    fn check_public_key(
        &self,
        resolved: &packed::ResolvedInputVec,
        index: u32,
        pk: &[u8],
    ) -> Result<(), String> {
        if pk.len() != PUBLIC_KEY_BYTES {
            return Err("SQIsign public key must contain 83 bytes".into());
        }
        if sha3_256(pk).as_slice()
            != resolved
                .get(index as usize)
                .unwrap()
                .output()
                .lock()
                .args()
                .raw_data()
                .as_ref()
        {
            return Err("Public key does not match the input lock".into());
        }
        Ok(())
    }

    fn context(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
    ) -> Result<(packed::SigningContextBuilder, Vec<Vec<u32>>), String> {
        let groups = self.groups(tx, resolved)?;
        let mut witnesses: Vec<_> = tx.witnesses().into_iter().collect();
        if witnesses.len() != groups.len() {
            return Err("Exactly one authorization proof is required per lock group".into());
        }
        for (first, group) in groups.iter().enumerate() {
            let witness = witnesses
                .get(first)
                .ok_or("Missing authorization witness")?;
            let args = witness_args(witness)?;
            let lock = args
                .lock()
                .to_opt()
                .ok_or("Missing authorization lock field")?;
            let payload = lock.raw_data();
            if payload.len() != LOCK_WITNESS_BYTES {
                return Err("SQIsign witness lock must contain exactly 283 bytes".into());
            }
            self.check_public_key(resolved, group[0], &payload[..PUBLIC_KEY_BYTES])?;
            let mut normalized = [0; LOCK_WITNESS_BYTES];
            normalized[..PUBLIC_KEY_BYTES].copy_from_slice(&payload[..PUBLIC_KEY_BYTES]);
            witnesses[first] = args
                .as_builder()
                .lock(Some(Bytes::copy_from_slice(&normalized)).pack())
                .build()
                .as_bytes()
                .pack();
        }
        checked_size([
            28,
            4 + SIGNING_DOMAIN.len(),
            32,
            tx.raw().total_size(),
            resolved.total_size(),
            tx.witnesses().total_size(),
            4,
            groups
                .iter()
                .map(Vec::len)
                .max()
                .unwrap()
                .checked_mul(4)
                .ok_or("Signing context size overflow")?,
        ])?;
        let context = packed::SigningContext::new_builder()
            .domain(Bytes::from_static(SIGNING_DOMAIN).pack())
            .genesis_hash(self.genesis_hash.clone())
            .raw(
                Bytes::from(
                    tx.raw()
                        .compact_body()
                        .ok_or("Unsupported payment fields")?,
                )
                .pack(),
            )
            .resolved_inputs(resolved.clone())
            .normalized_witnesses(witnesses.pack());
        Ok((context, groups))
    }

    fn group_context(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
        first_input: u32,
    ) -> Result<packed::SigningContextBuilder, String> {
        let (context, groups) = self.context(tx, resolved)?;
        let group = groups
            .into_iter()
            .find(|group| group[0] == first_input)
            .ok_or("Signing index must be the group's lowest input index")?;
        Ok(context.group_indices(group.pack()))
    }

    pub fn signing_context(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
        first_input: u32,
    ) -> Result<packed::SigningContext, String> {
        Ok(self.group_context(tx, resolved, first_input)?.build())
    }

    pub fn signing_digest(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
        first_input: u32,
    ) -> Result<[u8; 32], String> {
        digest(self.group_context(tx, resolved, first_input)?)
    }

    /// Every group's public key and zero signature slot must be prepared before signing any group.
    pub fn sign_group(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
        first_input: u32,
        private_key: &PrivateKey,
    ) -> Result<packed::Transaction, String> {
        let digest = self.signing_digest(tx, resolved, first_input)?;
        let sqisign = Sqisign::new();
        let mut witnesses: Vec<_> = tx.witnesses().into_iter().collect();
        let proof_index = self
            .groups(tx, resolved)?
            .iter()
            .position(|group| group[0] == first_input)
            .ok_or("Signing index must be the group's lowest input index")?;
        let args = witness_args(&witnesses[proof_index])?;
        let mut payload = args.lock().to_opt().unwrap().raw_data().to_vec();
        if &payload[..PUBLIC_KEY_BYTES] != sqisign.public_key_from_private(private_key) {
            return Err("Private key does not match the group's public key".into());
        }
        payload[PUBLIC_KEY_BYTES..].copy_from_slice(&sqisign.sign(&digest, private_key)?);
        witnesses[proof_index] = args
            .as_builder()
            .lock(Some(Bytes::from(payload)).pack())
            .build()
            .as_bytes()
            .pack();
        Ok(tx.clone().as_builder().witnesses(witnesses.pack()).build())
    }

    /// Verifies all standard groups; chain state, type scripts, and cycle limits are checked by the node.
    pub fn verify(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
    ) -> Result<(), String> {
        self.verify_with_limit(tx, resolved, u64::MAX).map(|_| ())
    }

    /// Checks the complete deterministic charge before calling the native verifier.
    pub fn verify_with_limit(
        &self,
        tx: &packed::Transaction,
        resolved: &packed::ResolvedInputVec,
        max_cycles: u64,
    ) -> Result<u64, String> {
        let (context, groups) = self.context(tx, resolved)?;
        let cycles = u64::try_from(groups.len())
            .ok()
            .and_then(|count| count.checked_mul(SQISIGN_VERIFY_CYCLES))
            .ok_or("SQIsign verification charge overflow")?;
        if cycles > max_cycles {
            return Err(format!(
                "ExceededMaximumCycles: expect cycles <= {max_cycles}"
            ));
        }
        let sqisign = Sqisign::new();
        for (index, group) in groups.into_iter().enumerate() {
            let args = witness_args(&tx.witnesses().get(index).unwrap())?;
            let payload = args.lock().to_opt().unwrap().raw_data();
            let digest = digest(context.clone().group_indices(group.pack()))?;
            if !sqisign.verify(
                &digest,
                &payload[PUBLIC_KEY_BYTES..],
                &payload[..PUBLIC_KEY_BYTES],
            )? {
                return Err("Invalid SQIsign transaction signature".into());
            }
        }
        Ok(cycles)
    }
}

fn witness_args(witness: &packed::Bytes) -> Result<packed::WitnessArgs, String> {
    if witness.is_empty() {
        return Ok(packed::WitnessArgs::default());
    }
    packed::WitnessArgs::from_slice(&witness.raw_data()).map_err(|_| "Malformed WitnessArgs".into())
}

fn checked_size(lengths: impl IntoIterator<Item = usize>) -> Result<usize, String> {
    let size = lengths
        .into_iter()
        .try_fold(0usize, |size, length| size.checked_add(length))
        .ok_or("Molecule size overflow")?;
    u32::try_from(size).map_err(|_| "Molecule size exceeds Uint32")?;
    Ok(size)
}

struct DigestWriter(Sha3);

impl io::Write for DigestWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn digest(context: packed::SigningContextBuilder) -> Result<[u8; 32], String> {
    let mut writer = DigestWriter(Sha3::v256());
    context
        .write(&mut writer)
        .map_err(|_| "Could not serialize signing context")?;
    let mut output = [0; 32];
    writer.0.finalize(&mut output);
    Ok(output)
}

#[cfg(test)]
mod tests;
