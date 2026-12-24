//! The `dot` command as a native Rust CLI — the Rust port of the Bash
//! `bin/dot` (unit 02, issue #237).
//!
//! P1 landed SLOTH_PATH resolution; P2 lands the built-ins (`-v`, `-l`,
//! `--prefix`, `shellenv`, update delegation) and `-h` help rendered from the
//! shipped `##?` block through the docparser library. Dispatch
//! (`<context> <script>`), the picker and completions arrive in P3/P4.

pub mod builtins;
pub mod resolve;

pub use resolve::{Resolution, resolve_sloth_path};
