//! The single self-contained `sloth` binary (unit 13, issue #342) — library
//! target the binary and later units consume.
//!
//! P1 lands scripts-directory resolution with the `DOT_SCRIPTS_DIR`
//! first-searched binding (D3) and the `DOT_UP_EXTENSIONS` parser (D4).
//! P2 lands the `dot`/`up` side-pass (`passthrough`) and the `sloth` script
//! runner (`runner`). P3/P4 land the native passthroughs and self-update.

pub mod env_config;
pub mod passthrough;
pub mod runner;

pub use env_config::{ScriptsDirs, resolve_scripts_dir, resolved_scripts_dirs, up_extensions};
