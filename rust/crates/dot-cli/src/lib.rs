//! `dot-cli` — the `dot` command as a native Rust CLI (unit 02).
//!
//! P1 scope: SLOTH_PATH resolution parity with the Bash `bin/dot` preamble
//! (`resolve`), exposed as the library API unit 03 consumes. Built-ins, usage
//! match and dispatch land in P2/P3; the shim in P4.

pub mod resolve;

pub use resolve::{Resolution, resolve_sloth_path};
