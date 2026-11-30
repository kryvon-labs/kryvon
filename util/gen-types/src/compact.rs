//! Canonical native payments; tag zero retains the cellbase/genesis table encoding.
use crate::{
    borrow::ToOwned,
    core::{SQISIGN_LOCK_CODE_HASH, SQISIGN_PROOF_BYTES},
    packed,
    prelude::*,
    vec::Vec,
};

impl packed::RawTransaction {
    /// Compact raw payment body, or None when supplied fields cannot be represented.
    pub fn compact_body(&self) -> Option<Vec<u8>> {
        packed::RawTransactionReader::verify(self.as_slice(), false).ok()?;
        let inputs = self.inputs();
        let outputs = self.outputs();
        let data = self.outputs_data();
        if u32::from(self.version()) != 0
            || !self.cell_deps().is_empty()
            || !self.header_deps().is_empty()
            || !(1..=255).contains(&inputs.len())
            || !(1..=255).contains(&outputs.len())
            || data.len() != outputs.len()
            || data.into_iter().any(|value| !value.is_empty())
        {
            return None;
        }
        let mut body = Vec::with_capacity(3 + 33 * inputs.len() + 40 * outputs.len());
        body.extend_from_slice(&[1, inputs.len() as u8, outputs.len() as u8]);
        for input in inputs {
            let out = input.previous_output();
            let index = u32::from(out.index());
            if u64::from(input.since()) != 0 || index >= 255 {
                return None;
            }
            body.extend_from_slice(out.tx_hash().as_slice());
            body.push(index as u8);
        }
        for output in outputs {
            let lock = output.lock();
            if lock.code_hash().as_slice() != SQISIGN_LOCK_CODE_HASH
                || u8::from(lock.hash_type()) != 0
                || lock.args().len() != 32
                || output.type_().is_some()
            {
                return None;
            }
            body.extend_from_slice(output.capacity().as_slice());
            body.extend_from_slice(&lock.args().raw_data());
        }
        Some(body)
    }
}

impl packed::Transaction {
    /// Whether this entity uses the compact ordinary-payment encoding.
    pub fn is_compact_payment(&self) -> bool {
        self.as_slice().first() == Some(&1)
    }
}

fn proofs(witnesses: &packed::BytesVec, inputs: usize) -> Option<Vec<u8>> {
    if witnesses.len() > inputs {
        return None;
    }
    let mut bytes = Vec::with_capacity(witnesses.len() * SQISIGN_PROOF_BYTES);
    for witness in witnesses.clone() {
        let args = packed::WitnessArgs::from_slice(&witness.raw_data()).ok()?;
        if args.input_type().is_some() || args.output_type().is_some() {
            return None;
        }
        let lock = args.lock().to_opt()?;
        if lock.len() != SQISIGN_PROOF_BYTES {
            return None;
        }
        bytes.extend_from_slice(&lock.raw_data());
    }
    Some(bytes)
}

pub(crate) fn encode(raw: &packed::RawTransaction, witnesses: &packed::BytesVec) -> Vec<u8> {
    if let Some(mut body) = raw.compact_body() {
        if let Some(proofs) = proofs(witnesses, raw.inputs().len()) {
            body.extend_from_slice(&proofs);
            return body;
        }
    }
    // Preserve unsupported submitted fields for validation instead of discarding them.
    // Only a null-input cellbase is accepted with this encoding by verify().
    let raw_len = raw.as_slice().len();
    let total = 12 + raw_len + witnesses.as_slice().len();
    let mut bytes = Vec::with_capacity(total + 1);
    bytes.push(0);
    for number in [total, 12, 12 + raw_len] {
        bytes.extend_from_slice(&molecule::pack_number(
            u32::try_from(number).expect("Transaction size exceeds Uint32"),
        ));
    }
    bytes.extend_from_slice(raw.as_slice());
    bytes.extend_from_slice(witnesses.as_slice());
    bytes
}

pub(crate) fn verify(bytes: &[u8], _compatible: bool) -> molecule::error::VerificationResult<()> {
    use molecule::verification_error as ve;
    use packed::TransactionReader;
    if bytes.first() == Some(&0) {
        let table = &bytes[1..];
        if table.len() < 12 {
            return ve!(TransactionReader, HeaderIsBroken, 12, table.len());
        }
        let total = molecule::unpack_number(table) as usize;
        let first = molecule::unpack_number(&table[4..]) as usize;
        let second = molecule::unpack_number(&table[8..]) as usize;
        if total != table.len() || first != 12 || second < first || second > total {
            return ve!(TransactionReader, OffsetsNotMatch);
        }
        packed::RawTransactionReader::verify(&table[first..second], false)?;
        packed::BytesVecReader::verify(&table[second..], false)?;
        let raw = packed::RawTransactionReader::new_unchecked(&table[first..second]);
        let inputs = raw.inputs();
        if inputs.len() != 1
            || inputs.get_unchecked(0).previous_output().as_slice()
                != packed::OutPoint::new_builder()
                    .index(u32::MAX)
                    .build()
                    .as_slice()
        {
            return ve!(TransactionReader, OffsetsNotMatch);
        }
        return Ok(());
    }
    if bytes.len() < 3 || bytes[0] != 1 || bytes[1] == 0 || bytes[2] == 0 {
        return ve!(TransactionReader, HeaderIsBroken, 3, bytes.len());
    }
    let inputs = usize::from(bytes[1]);
    let body = 3 + 33 * inputs + 40 * usize::from(bytes[2]);
    if bytes.len() < body
        || !(bytes.len() - body).is_multiple_of(SQISIGN_PROOF_BYTES)
        || (bytes.len() - body) / SQISIGN_PROOF_BYTES > inputs
    {
        return ve!(TransactionReader, OffsetsNotMatch);
    }
    let entries = &bytes[3..3 + 33 * inputs];
    for (index, input) in entries.chunks_exact(33).enumerate() {
        if input[32] == 255
            || entries[..index * 33]
                .chunks_exact(33)
                .any(|previous| previous == input)
        {
            return ve!(TransactionReader, OffsetsNotMatch);
        }
    }
    Ok(())
}

pub(crate) fn decode(bytes: &[u8]) -> (packed::RawTransaction, packed::BytesVec) {
    if bytes[0] == 0 {
        let table = &bytes[1..];
        let second = molecule::unpack_number(&table[8..]) as usize;
        return (
            packed::RawTransaction::new_unchecked(molecule::bytes::Bytes::copy_from_slice(
                &table[12..second],
            )),
            packed::BytesVec::new_unchecked(molecule::bytes::Bytes::copy_from_slice(
                &table[second..],
            )),
        );
    }
    let inputs = usize::from(bytes[1]);
    let outputs = usize::from(bytes[2]);
    let output_start = 3 + 33 * inputs;
    let body = output_start + 40 * outputs;
    let raw = packed::RawTransaction::new_builder()
        .inputs(
            bytes[3..output_start]
                .chunks_exact(33)
                .map(|entry| {
                    packed::CellInput::new_builder()
                        .previous_output(
                            packed::OutPoint::new_builder()
                                .tx_hash(packed::Byte32::from_slice(&entry[..32]).unwrap())
                                .index(u32::from(entry[32]))
                                .build(),
                        )
                        .build()
                })
                .collect::<packed::CellInputVec>(),
        )
        .outputs(
            bytes[output_start..body]
                .chunks_exact(40)
                .map(|entry| {
                    packed::CellOutput::new_builder()
                        .capacity(packed::Uint64::from_slice(&entry[..8]).unwrap())
                        .lock(
                            packed::Script::new_builder()
                                .code_hash(SQISIGN_LOCK_CODE_HASH)
                                .args(molecule::bytes::Bytes::copy_from_slice(&entry[8..]).pack())
                                .build(),
                        )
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
    let witnesses = bytes[body..]
        .chunks_exact(SQISIGN_PROOF_BYTES)
        .map(|proof| {
            packed::WitnessArgs::new_builder()
                .lock(Some(molecule::bytes::Bytes::copy_from_slice(proof)).pack())
                .build()
                .as_bytes()
                .pack()
        })
        .collect();
    (raw, witnesses)
}

#[cfg(test)]
mod tests;
