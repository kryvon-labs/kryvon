use super::*;

const PREMINE: &str = "kry1ql34pfmazrhdfs05xx4yu93sp2yepg7s7xppnmduwqgntl660nyyq6zrd7k";
const HASH: [u8; 32] = [
    0xfc, 0x6a, 0x14, 0xef, 0xa2, 0x1d, 0xda, 0x98, 0x3e, 0x86, 0x35, 0x49, 0xc2, 0xc6, 0x01, 0x51,
    0x32, 0x14, 0x7a, 0x1e, 0x30, 0x43, 0x3d, 0xb7, 0x8e, 0x02, 0x26, 0xbf, 0xeb, 0x4f, 0x99, 0x08,
];

#[test]
fn independent_wallet_vector_and_public_key_derivation() {
    assert_eq!(from_hash(&HASH), PREMINE);
    assert_eq!(recipient_hash(PREMINE), Ok(HASH));
    assert_eq!(recipient_hash(&PREMINE.to_uppercase()), Ok(HASH));
    let pk = [0x42; crate::sqisign::PUBLIC_KEY_BYTES];
    assert_eq!(
        recipient_hash(&from_public_key(&pk).unwrap()),
        Ok(kryvon_hash::sha3_256(&pk))
    );
    for length in [0, 82, 84, 200] {
        assert!(from_public_key(&vec![0; length]).is_err());
    }
}

#[test]
fn wrong_checksum_case_version_hrp_length_and_padding_fail() {
    for value in [
        "",
        &PREMINE[1..],
        &PREMINE.to_owned().replace("kry", "Kry"),
        &PREMINE.to_owned().replace("rd7k", "rd7q"),
    ] {
        assert!(recipient_hash(value).is_err());
    }
    let hrp = Hrp::parse("kry").unwrap();
    for (prefix, version, length) in [
        ("krx", Fe32::Q, 32),
        ("kry", Fe32::P, 32),
        ("kry", Fe32::Q, 31),
    ] {
        let wrong_hrp = Hrp::parse(prefix).unwrap();
        let encoded: String = std::iter::once(version)
            .chain(vec![0; length].into_iter().bytes_to_fes())
            .with_checksum::<Bech32m>(&wrong_hrp)
            .chars()
            .collect();
        assert!(recipient_hash(&encoded).is_err());
    }
    let mut words: Vec<_> = HASH.iter().copied().bytes_to_fes().collect();
    *words.last_mut().unwrap() = Fe32::try_from(u8::from(*words.last().unwrap()) | 1).unwrap();
    let bad_padding: String = std::iter::once(Fe32::Q)
        .chain(words)
        .with_checksum::<Bech32m>(&hrp)
        .chars()
        .collect();
    assert!(recipient_hash(&bad_padding).is_err());
    let old_checksum: String = std::iter::once(Fe32::Q)
        .chain(HASH.iter().copied().bytes_to_fes())
        .with_checksum::<bech32::Bech32>(&hrp)
        .chars()
        .collect();
    assert!(recipient_hash(&old_checksum).is_err());
}

proptest::proptest! {
    #[test]
    fn all_hashes_roundtrip(hash in proptest::array::uniform32(proptest::num::u8::ANY)) {
        proptest::prop_assert_eq!(recipient_hash(&from_hash(&hash)), Ok(hash));
    }
}
