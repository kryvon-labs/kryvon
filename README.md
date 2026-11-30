# KRYVON

KRYVON is a public, permissionless, quantum-resistant layer-1 blockchain using proof of work and post-quantum SQIsign signatures.

## Quick Start

On Linux or macOS, use Rust 1.95.0, a C/C++ toolchain, CMake, and libclang. Run these commands from the repository root to build KRYVON and start a development node under `target/`.

```sh
cargo build --release --locked --bin kryvon
./target/release/kryvon -C target/kryvon-quick-start init --chain dev
./target/release/kryvon -C target/kryvon-quick-start run
```

In a second terminal, query the node for its current block height.

```sh
curl -fsS -H 'content-type: application/json' \
  --data '{"id":1,"jsonrpc":"2.0","method":"get_tip_block_number","params":[]}' \
  http://127.0.0.1:8114
```

A fresh development node returns `0x0` as the result. Press Ctrl+C to stop the node and use the same `run` command to restart it with its existing data.

By default, RPC listens on `127.0.0.1:8114` and P2P listens on all IPv4 interfaces on port `8115`.

## Join a Network

Use `--chain mainnet` or `--chain testnet` during initialization, with a separate node directory for each chain. The default bootnode list is empty. Set `network.bootnodes` in the generated `kryvon.toml` to connect to peers.

KRYVON mainnet uses the Eaglesong mining algorithm.

## How to Contribute

See [CONTRIBUTING.md](CONTRIBUTING.md) for the contribution workflow.

## License

KRYVON is released under the MIT license. See [COPYING](COPYING).
