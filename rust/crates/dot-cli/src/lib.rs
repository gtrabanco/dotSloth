//! The `dot` command as a native Rust CLI — the Rust port of the Bash
//! `bin/dot` (unit 02, issue #237).
//!
//! P1 landed SLOTH_PATH resolution; P2 lands the built-ins (`-v`, `-l`,
//! `--prefix`, `shellenv`, update delegation) and `-h` help rendered from the
//! shipped `##?` block through the docparser library; P3 lands the dispatch
//! core (`<context> <script>` resolution, exec-vs-source, argv forwarding);
//! P4 lands the `completions` emitter (S3).

pub mod builtins;
pub mod completions;
pub mod dispatch;
pub mod resolve;

pub use resolve::{Resolution, resolve_sloth_path};
