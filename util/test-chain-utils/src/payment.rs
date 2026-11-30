use kryvon_crypto::sqisign::{PrivateKey, Sqisign};
use kryvon_crypto::transaction::{SQISIGN_LOCK_CODE_HASH, SqisignAuthorization};
use kryvon_types::{core::ScriptHashType, packed, prelude::*};

/// Public round-3 KAT key, exclusively for disposable test fixtures.
pub fn payment_key() -> &'static PrivateKey {
    static KEY: std::sync::LazyLock<PrivateKey> = std::sync::LazyLock::new(|| {
        let vector = include_str!("../../crypto/src/pqisgin/KAT/PQCsignKAT_270_SQIsign_p324_3.rsp");
        let hex = vector
            .lines()
            .find_map(|line| line.strip_prefix("sk = "))
            .unwrap();
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
            .collect();
        Sqisign::new().private_key_from_bytes(bytes).unwrap()
    });
    &KEY
}

/// Signs a payment owned by the public test key against authoritative cells.
pub fn sign_payment(
    tx: &packed::Transaction,
    inputs: &packed::ResolvedInputVec,
    genesis: &packed::Byte32,
) -> Result<packed::Transaction, String> {
    let code = SQISIGN_LOCK_CODE_HASH.pack();
    let auth = SqisignAuthorization {
        genesis_hash: genesis,
        code_hash: &code,
        hash_type: ScriptHashType::Data,
    };
    let key = payment_key();
    let pk = Sqisign::new().public_key_from_private(key);
    let tx = auth.prepare_witnesses(tx, inputs, &[pk])?;
    auth.sign_group(&tx, inputs, 0, key)
}
