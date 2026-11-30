# kryvon-sqisign

This workspace library and `sqisign-experiment` CLI share one Rust FFI wrapper
around the repository's SQIsign C implementation. The build pins `p324_3`
(Level I) and the portable `ref` implementation. Other parameter sets and
implementation overrides are rejected.

| Public key | Secret key | Detached signature |
| ---: | ---: | ---: |
| 83 bytes | 270 bytes | 200 bytes |

Requires Rust/Cargo, CMake 3.13+, a C11 compiler, and the host archive tools on
macOS or Linux/Unix. Cross-compilation is not configured. Native dependencies
are built in Release and linked statically, without a runtime dylib/rpath.
The native signing build uses the system RNG; deterministic test RNGs are
excluded from the library.

```sh
cargo test -p kryvon-sqisign
cargo run --release -p kryvon-sqisign --bin sqisign-experiment -- --message "SQIsign" --iterations 5
```

The CLI times library calls; the library has no timing calls. Key generation
returns a public/private pair, signing returns a fixed 200-byte array, and
verification validates public-key/signature lengths before entering C.
Private-key buffers are cleared on drop and never printed.

The serialized private key stores the public key in its first 83 bytes.
`public_key_from_private` borrows this prefix without allocation. Import checks
that a private-key buffer contains exactly 270 bytes; imported keys must come
from trusted local key storage, since the native decoder has no validation
result for malformed secret-key contents.

```sh
cargo run --release -p kryvon-sqisign -- --save-private-key /tmp/sqisign-private-key.bin
cargo run --release -p kryvon-sqisign -- --recover-public-key /tmp/sqisign-private-key.bin
```

Saving creates a new file with Unix permissions 0600 and preserves existing
files. The tests cover the 100 bundled round-3 known-answer verification vectors,
public-key recovery, empty/UTF-8 messages, invalid lengths, malformed public
data, altered messages/signatures, and unrelated keys.
