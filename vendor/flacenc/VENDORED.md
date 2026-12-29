# flacenc 0.5.1

Source is the published `flacenc` 0.5.1 crate from crates.io, licensed under Apache-2.0. The original license is in `LICENSE`.

- Repository https://github.com/yotarok/flacenc-rs/
- Upstream revision `4e9e73ae9a5072bd3de904c4a516401f425fde07`
- Original crate SHA-256 `74c892c2b5fa08f967e8b5ad29121570b4762202f2402033ce08479ec65eccd0`

Kiri Files pins `heapless` to 0.9.4 to resolve RUSTSEC-2026-0574 through RUSTSEC-2026-0582. Two `Vec::from_slice` error mappings accept the new capacity error type. Encoding algorithms are unchanged.

The published source, build script, manifest, README, changelog and license are retained. Registry metadata, the upstream lockfile and development automation are omitted. Regression coverage is in `rf-convert` audio tests, including lossless FLAC decoding and short final blocks.
