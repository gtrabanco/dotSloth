//! The single self-contained `sloth` binary (unit 13, issue #342) — library
//! target the binary and later units consume.
//!
//! P1 lands scripts-directory resolution with the `DOT_SCRIPTS_DIR`
//! first-searched binding (D3) and the `DOT_UP_EXTENSIONS` parser (D4).
//! P2 lands the `dot`/`up` side-pass (`passthrough`) and the `sloth` script
//! runner (`runner`). P3 adds the native passthroughs (`launcher` for `open`,
//! `clipboard` for `pbcopy`/`pbpaste`); P4 lands self-update.

pub mod clipboard;
pub mod env_config;
pub mod launcher;
pub mod passthrough;
pub mod runner;
pub mod self_update;

pub use env_config::{ScriptsDirs, resolve_scripts_dir, resolved_scripts_dirs, up_extensions};
