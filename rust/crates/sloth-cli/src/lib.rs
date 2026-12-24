//! The single self-contained `sloth` binary (unit 13, issue #342) — library
//! target the binary and later units consume.
//!
//! P1 lands scripts-directory resolution with the `DOT_SCRIPTS_DIR`
//! first-searched binding (D3) and the `DOT_UP_EXTENSIONS` parser (D4).
//! P2/P3 land the `dot`/`up` side-pass, the `sloth` runner and the native
//! passthroughs; P4 lands self-update on top of the `sloth-lib` bundle.

pub mod env_config;

pub use env_config::{ScriptsDirs, resolve_scripts_dir, resolved_scripts_dirs, up_extensions};
