# eip55-checksum

A small Rust implementation of EIP-55 address checksumming. The command normalizes a 20-byte Ethereum address to the mixed-case form defined by Keccak-256.

```sh
cargo run -- 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

The output is `0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359`.

Inputs may include a `0x` prefix; it is preserved in the result.
