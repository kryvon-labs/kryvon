# kryvon-crypto

The node uses native SQIsign Level I. Legacy secp and VM authorization have been
removed from the development payment profile.

`sqisign` re-exports the vendored native library: 83-byte public keys, 270-byte
secret keys, and 200-byte detached signatures. The build pins `p324_3` and `ref`,
uses the system RNG, and links statically.

`transaction::SqisignAuthorization` implements the approved native payment profile. Supply the
network's authoritative genesis hash, pinned lock code hash/hash type, and
resolved input outputs/data. Prepare all group public keys with
`prepare_witnesses`, then call `sign_group` at each group's lowest input index.
`verify` verifies every SQIsign group. Other authorization schemes are rejected.

The six-field Molecule signing context includes the domain
`KRYVON-TX-SQISIGN-V2`, the full genesis hash, compact raw body as `Bytes`,
authoritative resolved input cells, normalized witnesses, and current group
indices. Every group's 200-byte signature slot is normalized to zero. One proof
per group is ordered by its lowest input index, including groups that start
after input one. Type fields, dependencies, since values and extra witnesses
are rejected. The digest is SHA3-256; transaction IDs use BLAKE2b-256 over the
compact raw body, and witness IDs hash the complete compact payment.

Node validation resolves live cells, checks amounts/capacities and charges
14,000,000 accounting units per group. A signed one-input/two-output payment
uses 399 canonical bytes. See `../../docs/compact-payment-proposal.md` and
`../../docs/payment-fees.md` for the development format and fee rules.

Run with Rust 1.95:

```sh
cargo test -p kryvon-crypto
cargo test -p kryvon-sqisign -p kryvon-hash -p kryvon-gen-types
```

The tests cover the 100 bundled SQIsign verification vectors, SHA3 known answers,
an independently generated Molecule/SHA3 context vector, multi-group signing,
replay, altered transactions/cells/witnesses, malformed encodings, and overflow.
The context vector generator is `testdata/generate_signing_vector.py`.
