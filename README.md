# Universal Machine in Rust

Brady Hanks · University of Rhode Island · CSC 411

A 32-bit virtual machine that runs binary UM programs. It implements all 14 instructions, eight registers, segmented memory with reusable identifiers, and byte-oriented I/O.

## Run from the repository root

```sh
cargo test -p rum
cargo build --release -p rum
./target/release/rum path/to/program.um
```

To generate a sample program, run `python3 rum/tools/benchmark.py` and use `benchmark.um` as the input.

## Source guide

- [Execution loop](rum/src/machine.rs) — fetch, decode and execute one instruction at a time
- [Instruction decoder](rum/src/instruction.rs) — interpret the two word formats
- [Segmented memory](rum/src/memory.rs) — allocate, reuse and release segments
- [Tests](rum/tests) — instruction behavior and command-line I/O

The course supplied [bitpack](bitpack), which the decoder uses to extract fields. I used AI assistance to troubleshoot integer overflow, particularly `wrapping_add`. The portfolio version adds a Cargo workspace and AI-assisted documentation.
