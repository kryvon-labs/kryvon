This directory contains integration tests that test KRYVON binary. It does not contain unit tests, which can be found in [/network/src/tests](/network/src/tests), etc.

## Running tests locally
Before tests can be run locally, KRYVON binary must be built. See the [build from source & testing](/README.md#build-from-source--testing) for help.

The following command assumes that KRYVON binary is built as `../target/release/kryvon` and starting node on port 9000:

```bash
cargo run
```

Run specified specs:

```bash
cargo run -- --bin ../target/debug/kryvon spec1 spec2
```

See all available options:

```bash
cargo run -- --help
```
