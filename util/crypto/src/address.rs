//! Whitepaper §4: version-zero SHA3-256 SQIsign addresses.
use bech32::{
    Bech32m, Fe32, Hrp,
    primitives::{
        decode::CheckedHrpstring,
        iter::{ByteIterExt, Fe32IterExt},
    },
};

/// Canonical 63-character lowercase address for a native recipient hash.
pub fn from_hash(hash: &[u8; 32]) -> String {
    let hrp = Hrp::parse("kry").expect("fixed HRP");
    std::iter::once(Fe32::Q)
        .chain(hash.iter().copied().bytes_to_fes())
        .with_checksum::<Bech32m>(&hrp)
        .chars()
        .collect()
}

/// Derives the address from an encoded 83-byte SQIsign public key.
pub fn from_public_key(public_key: &[u8]) -> Result<String, &'static str> {
    if public_key.len() != crate::sqisign::PUBLIC_KEY_BYTES {
        return Err("SQIsign public key must contain 83 bytes");
    }
    Ok(from_hash(&kryvon_hash::sha3_256(public_key)))
}

/// Validates HRP, Bech32m checksum, version, case, payload length and padding.
pub fn recipient_hash(address: &str) -> Result<[u8; 32], &'static str> {
    let invalid = "Invalid version-zero Kryvon Bech32m address";
    if address.len() != 63 {
        return Err(invalid);
    }
    let mut checked = CheckedHrpstring::new::<Bech32m>(address).map_err(|_| invalid)?;
    if checked.hrp() != Hrp::parse("kry").expect("fixed HRP")
        || checked.remove_witness_version() != Some(Fe32::Q)
    {
        return Err(invalid);
    }
    checked.validate_segwit_padding().map_err(|_| invalid)?;
    let mut bytes = checked.byte_iter();
    if bytes.len() != 32 {
        return Err(invalid);
    }
    let mut hash = [0; 32];
    for byte in &mut hash {
        *byte = bytes.next().ok_or(invalid)?;
    }
    Ok(hash)
}

#[cfg(test)]
mod tests;
