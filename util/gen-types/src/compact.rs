//! Canonical native payments; tag zero retains the cellbase/genesis table encoding.
//! Tag 1 uses byte counts and indices. Tag 2 uses little-endian Molecule Uint32 fields
//! and is required when either count exceeds 255 or an input index is at least 255.
use crate::{
    borrow::ToOwned,
    core::{SQISIGN_LOCK_CODE_HASH, SQISIGN_PROOF_BYTES},
    packed,
    prelude::*,
    vec::Vec,
};
#[cfg(not(feature = "std"))]
use alloc::collections::BTreeSet;
#[cfg(feature = "std")]
use std::collections::BTreeSet;

const LEGACY_PAYMENT: u8 = 1;
const WIDE_PAYMENT: u8 = 2;
const BYTE_COUNT_MAX: usize = u8::MAX as usize;
const BYTE_INDEX_LIMIT: u32 = u8::MAX as u32;
const HASH_LEN: usize = packed::Byte32::TOTAL_SIZE;
const OUTPUT_LEN: usize = packed::Uint64::TOTAL_SIZE + HASH_LEN;
// Molecule framing for the six raw fields, including the version and vector headers.
const RAW_BASE_LEN: usize = (packed::RawTransaction::FIELD_COUNT + 7) * molecule::NUMBER_SIZE;
// Capacity and address, plus the lock identity, two table headers, and the vector/Bytes framing.
const DECODED_OUTPUT_LEN: usize = OUTPUT_LEN
    + HASH_LEN
    + 1
    + (packed::CellOutput::FIELD_COUNT + packed::Script::FIELD_COUNT + 6) * molecule::NUMBER_SIZE;

struct PaymentLayout {
    header_len: usize,
    input_len: usize,
    output_offset: usize,
    body_len: usize,
    inputs: usize,
    outputs: usize,
}

impl PaymentLayout {
    fn new(count_len: usize, inputs: usize, outputs: usize) -> Option<Self> {
        if inputs == 0 || outputs == 0 {
            return None;
        }
        // The compact body is smaller than the decoded table, which must fit in Uint32.
        let raw_len = RAW_BASE_LEN
            .checked_add(inputs.checked_mul(packed::CellInput::TOTAL_SIZE)?)?
            .checked_add(outputs.checked_mul(DECODED_OUTPUT_LEN)?)?;
        u32::try_from(raw_len).ok()?;
        let header_len = 1 + 2 * count_len;
        let input_len = HASH_LEN + count_len;
        let output_offset = header_len + inputs * input_len;
        let body_len = output_offset + outputs * OUTPUT_LEN;
        Some(Self {
            header_len,
            input_len,
            output_offset,
            body_len,
            inputs,
            outputs,
        })
    }

    fn from_slice(bytes: &[u8]) -> Option<Self> {
        match *bytes.first()? {
            LEGACY_PAYMENT => {
                Self::new(1, usize::from(*bytes.get(1)?), usize::from(*bytes.get(2)?))
            }
            WIDE_PAYMENT => {
                let width = molecule::NUMBER_SIZE;
                let counts = bytes.get(1..1 + 2 * width)?;
                let inputs = usize::try_from(molecule::unpack_number(counts)).ok()?;
                let outputs = usize::try_from(molecule::unpack_number(&counts[width..])).ok()?;
                Self::new(width, inputs, outputs)
            }
            _ => None,
        }
    }
}

#[cfg(any(feature = "calc-hash", feature = "std"))]
pub(crate) fn raw_payment_bytes(bytes: &[u8]) -> Option<&[u8]> {
    bytes.get(..PaymentLayout::from_slice(bytes)?.body_len)
}

impl packed::RawTransaction {
    /// Compact raw payment body, or None when supplied fields cannot be represented.
    pub fn compact_body(&self) -> Option<Vec<u8>> {
        packed::RawTransactionReader::verify(self.as_slice(), false).ok()?;
        let inputs = self.inputs();
        let inputs = inputs.as_reader();
        let outputs = self.outputs();
        let data = self.outputs_data();
        if u32::from(self.version()) != 0
            || !self.cell_deps().is_empty()
            || !self.header_deps().is_empty()
            || data.len() != outputs.len()
            || data.into_iter().any(|value| !value.is_empty())
        {
            return None;
        }
        let wide = inputs.len().max(outputs.len()) > BYTE_COUNT_MAX
            || inputs
                .iter()
                .any(|input| u32::from(input.previous_output().index()) >= BYTE_INDEX_LIMIT);
        let width = if wide { molecule::NUMBER_SIZE } else { 1 };
        let layout = PaymentLayout::new(width, inputs.len(), outputs.len())?;
        let mut body = Vec::with_capacity(layout.body_len);
        if wide {
            body.push(WIDE_PAYMENT);
            for count in [inputs.len(), outputs.len()] {
                body.extend_from_slice(&molecule::pack_number(u32::try_from(count).ok()?));
            }
        } else {
            body.extend_from_slice(&[LEGACY_PAYMENT, inputs.len() as u8, outputs.len() as u8]);
        }
        for input in inputs.iter() {
            let out = input.previous_output();
            if u64::from(input.since()) != 0 || u32::from(out.index()) == u32::MAX {
                return None;
            }
            body.extend_from_slice(&out.as_slice()[..layout.input_len]);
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
        matches!(
            self.as_slice().first(),
            Some(&LEGACY_PAYMENT | &WIDE_PAYMENT)
        )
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

fn verify_table(table: &[u8]) -> molecule::error::VerificationResult<usize> {
    use molecule::verification_error as ve;
    use packed::TransactionReader;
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
    Ok(second)
}

pub(crate) fn decode_internal(bytes: &[u8]) -> Option<(packed::RawTransaction, packed::BytesVec)> {
    if bytes.first() == Some(&0) {
        // Builders retain unsupported fields so validation can reject the original transaction.
        verify_table(&bytes[1..]).ok()?;
    } else {
        verify(bytes, false).ok()?;
    }
    Some(decode(bytes))
}

pub(crate) fn verify(bytes: &[u8], _compatible: bool) -> molecule::error::VerificationResult<()> {
    use molecule::verification_error as ve;
    use packed::TransactionReader;
    if bytes.first() == Some(&0) {
        let table = &bytes[1..];
        let second = verify_table(table)?;
        let raw = packed::RawTransactionReader::new_unchecked(&table[12..second]);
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
    let Some(layout) = PaymentLayout::from_slice(bytes) else {
        return ve!(TransactionReader, HeaderIsBroken, 3, bytes.len());
    };
    let Some(proofs) = bytes.get(layout.body_len..) else {
        return ve!(TransactionReader, OffsetsNotMatch);
    };
    let proof_count = proofs.len() / SQISIGN_PROOF_BYTES;
    // Each decoded proof adds a WitnessArgs table, two Bytes lengths and a vector offset.
    let witness_len = proof_count
        .checked_mul(
            SQISIGN_PROOF_BYTES + (packed::WitnessArgs::FIELD_COUNT + 4) * molecule::NUMBER_SIZE,
        )
        .and_then(|len| len.checked_add(molecule::NUMBER_SIZE));
    if !proofs.len().is_multiple_of(SQISIGN_PROOF_BYTES)
        || proof_count > layout.inputs
        || u32::try_from(bytes.len()).is_err()
        || witness_len
            .and_then(|len| u32::try_from(len).ok())
            .is_none()
    {
        return ve!(TransactionReader, OffsetsNotMatch);
    }
    let entries = &bytes[layout.header_len..layout.output_offset];
    let inputs = entries.chunks_exact(layout.input_len);
    if bytes[0] == LEGACY_PAYMENT {
        for (index, input) in inputs.enumerate() {
            if input[HASH_LEN] == u8::MAX
                || entries[..index * layout.input_len]
                    .chunks_exact(layout.input_len)
                    .any(|previous| previous == input)
            {
                return ve!(TransactionReader, OffsetsNotMatch);
            }
        }
    } else {
        let mut needs_wide = layout.inputs.max(layout.outputs) > BYTE_COUNT_MAX;
        let mut outpoints = BTreeSet::new();
        for input in inputs {
            let index = molecule::unpack_number(&input[HASH_LEN..]);
            if index == u32::MAX || !outpoints.insert(input) {
                return ve!(TransactionReader, OffsetsNotMatch);
            }
            needs_wide |= index >= BYTE_INDEX_LIMIT;
        }
        if !needs_wide {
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
    let layout = PaymentLayout::from_slice(bytes).expect("valid compact payment header");
    let raw = packed::RawTransaction::new_builder()
        .inputs(
            bytes[layout.header_len..layout.output_offset]
                .chunks_exact(layout.input_len)
                .map(|entry| {
                    let (hash, index) = entry.split_at(HASH_LEN);
                    let index = match index {
                        [index] => u32::from(*index),
                        _ => molecule::unpack_number(index),
                    };
                    packed::CellInput::new_builder()
                        .previous_output(
                            packed::OutPoint::new_builder()
                                .tx_hash(packed::Byte32::from_slice(hash).unwrap())
                                .index(index)
                                .build(),
                        )
                        .build()
                })
                .collect::<packed::CellInputVec>(),
        )
        .outputs(
            bytes[layout.output_offset..layout.body_len]
                .chunks_exact(OUTPUT_LEN)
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
            (0..layout.outputs)
                .map(|_| packed::Bytes::default())
                .collect::<packed::BytesVec>(),
        )
        .build();
    let witnesses = bytes[layout.body_len..]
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
