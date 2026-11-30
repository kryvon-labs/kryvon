# kryvon-hash

This crate is a component of KRYVON.

KRYVON default hash function.

## Usage

If used in ***On-Chain Script***, you need to disable the default features and enable `kryvon-contract`.
```
default-features = false, features = ["kryvon-contract"]
```

Example:
```rust
use kryvon_hash::blake2b_256;

let input = b"kryvon";
let digest = blake2b_256(&input);
println!("kryvonhash({:?}) = {:?}", input, digest);
```
