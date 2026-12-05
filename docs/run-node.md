# Run a fresh KRYVON node and miner

For local development, wallet generation, RPC/P2P ports and payment commands,
see [the complete dev guide](dev-node-guide.md).

From the repository root, build the optimized node and miner:

```sh
cargo build --release --locked
./target/release/kryvon -C kryvon-mainnet init --chain mainnet --ba-arg kry1ql34pfmazrhdfs05xx4yu93sp2yepg7s7xppnmduwqgntl660nyyq6zrd7k
./target/release/kryvon -C kryvon-mainnet run
```

In a second terminal, from the same repository:

```sh
./target/release/kryvon -C kryvon-mainnet miner
```

The miner uses Eaglesong. The consensus objective is 60 seconds, with four-hour
epochs initially containing 240 blocks and adaptive bounds of 120–240 blocks.
The bundled mainnet genesis timestamp is 2026-11-30 10:29:00 UTC. The initial
target `0x1e02cbd3` gives a mean of roughly 60 seconds at 100 kH/s combined
hashrate. Actual block times vary. Use a fresh data directory for this genesis.

The genesis premine is exactly 3,000,000 KRVN to the supplied address. Mining
rewards also go to the `--ba-arg` address; spending requires its SQIsign private
key. An address or public key alone cannot sign a transfer. Keep private keys
out of node/miner configuration.

Check height and consensus through local RPC:

```sh
curl -s -H 'content-type: application/json' --data '{"id":1,"jsonrpc":"2.0","method":"get_tip_block_number","params":[]}' http://127.0.0.1:8114
curl -s -H 'content-type: application/json' --data '{"id":1,"jsonrpc":"2.0","method":"get_consensus","params":[]}' http://127.0.0.1:8114
```

Stop both processes with Ctrl+C. Run the same commands again to reuse this new
directory. Initialize it only once; existing config is not overwritten by default.
The previously authorized `kryvon-dev/data` database was deleted.

The generated mainnet config includes bootnodes for peer discovery. Edit
`network.bootnodes` or use `add_node` to connect to additional peers. P2P listens
at port 8115 and RPC is bound to 127.0.0.1:8114. Use `init --rpc-port` and
`--p2p-port` for alternate ports.

For the 60,000-ms local Dummy miner, see [the dev commands](dev-miner.md).
For exact payment sizes, minimum amounts and fees, see [payment fees](payment-fees.md).

Current limits: RPC has permissive CORS and no normal request authentication;
the standard profile includes Terminal, and dev additionally includes Debug.
P2P accepts all IPv4 interfaces and WebSocket upgrades. Issuance uses the fixed
height-based subsidy schedule from genesis.
