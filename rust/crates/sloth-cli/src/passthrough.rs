//! `sloth dot` / `sloth up` side-pass (P2, S1/S5) — the two delegating
//! subcommands.
//!
//! Neither re-implements the engine it fronts: `bin/dot` stays the dispatch
//! entry point (A3) and `bin/up` stays the update engine (D4/D6, INV-002).
//! This module only builds the argv and the environment those delegations
//! need, so the layer above (`main.rs`) is a thin spawn.
//!
//! - `dot`: the install's own `bin/dot` with argv untouched.
//! - `up`: `bin/sloth bin/up <args…>` (D6 — the `#!/usr/bin/env sloth`
//!   shebang's interpreter layer), with `DOT_UP_EXTENSIONS` filtering the
//!   `<package_managers>…` list binary-side (D4).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The environment a delegated child receives — `bin/dot`'s own preamble
/// exports these three before handing over (`bin/dot:19-20`, `:190`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DelegationEnv {
    pub sloth_path: Option<PathBuf>,
    pub dotly_path: Option<PathBuf>,
    pub dotfiles_path: Option<PathBuf>,
}

/// Build the delegation environment from the resolved values.
pub fn delegation_env(
    sloth_path: Option<&Path>,
    dotfiles_path: Option<&Path>,
    dotly_path: Option<&Path>,
) -> DelegationEnv {
    DelegationEnv {
        sloth_path: sloth_path.map(Path::to_path_buf),
        // `DOTLY_PATH` is the backward-compatibility alias of `SLOTH_PATH`
        // (INV-017); the Bash preamble sets it from SLOTH_PATH whenever it
        // resolves the install.
        dotly_path: dotly_path
            .map(Path::to_path_buf)
            .or_else(|| sloth_path.map(Path::to_path_buf)),
        dotfiles_path: dotfiles_path.map(Path::to_path_buf),
    }
}

/// `sloth dot <args…>` → `<root>/bin/dot <args…>` (A3): the install's own
/// shim (which picks the Rust `dot-cli` or its legacy body) with the argv
/// untouched.
pub fn dot_argv(argv: &[String], root: &Path) -> (PathBuf, Vec<String>) {
    (root.join("bin/dot"), argv.to_vec())
}

/// `sloth up <args…>` → `<root>/bin/sloth <root>/bin/up <args…>` (D6): the
/// update engine runs through the sloth interpreter, as its shebang
/// (`#!/usr/bin/env sloth`) implies.
pub fn up_argv(argv: &[String], root: &Path) -> (PathBuf, Vec<String>) {
    let mut args = Vec::with_capacity(argv.len() + 1);
    args.push(root.join("bin/up").display().to_string());
    args.extend(argv.iter().cloned());
    (root.join("bin/sloth"), args)
}

/// The `DOT_UP_EXTENSIONS` filter result (D4): the entries that matched a
/// `scripts/package/<name>` target, plus the unmatched ones that must be
/// warned about.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpFilter {
    pub kept: Vec<String>,
    pub warned: Vec<String>,
}

/// Keep every `entry` that names a `scripts/package/<entry>` target under one
/// of `roots`; the rest are warned (D4).
///
/// The target shape is the package-manager registration tree
/// (`scripts/package/` carries the manager scripts: `add`, `install`,
/// `update_all`, …; `scripts/package/src/package_managers` lists the managers
/// that own a recipe). A match is the `<entry>` file under
/// `scripts/package/` or a `scripts/package/src/package_managers/<entry>`
/// entry, so both the command scripts and the manager registrations count.
pub fn up_filter(entries: &[String], roots: &[PathBuf]) -> UpFilter {
    let mut kept = Vec::new();
    let mut warned = Vec::new();
    for entry in entries {
        if roots.iter().any(|root| package_target_exists(root, entry)) {
            kept.push(entry.clone());
        } else {
            warned.push(entry.clone());
        }
    }
    UpFilter { kept, warned }
}

/// Whether `root` carries a package target named `entry` (D4's
/// `scripts/package/*` filename expansion).
fn package_target_exists(root: &Path, entry: &str) -> bool {
    let package = root.join("scripts/package");
    package.join(entry).exists() || package.join("src/package_managers").join(entry).exists()
}

/// The stderr warning line for one unmatched `DOT_UP_EXTENSIONS` entry (D4).
pub fn unmatched_warning(entry: &str) -> String {
    format!("warning: no package target matches '{entry}'")
}

/// The environment `DOT_UP_EXTENSIONS` hands the child: the variable is
/// exported as given (D4 — the script layer still sees it).
pub fn up_env(passthrough: Option<&OsString>) -> Vec<(String, OsString)> {
    Vec::from([(
        "DOT_UP_EXTENSIONS".to_string(),
        passthrough.cloned().unwrap_or_default(),
    )])
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .collect()
}
