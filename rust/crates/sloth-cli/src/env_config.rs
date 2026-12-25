//! Scripts-directory resolution (`env_config.rs`, S2) and the
//! `DOT_UP_EXTENSIONS` parser (D4).
//!
//! D3 binding: when `DOT_SCRIPTS_DIR` is set to an existing directory it is
//! the **first-searched** root — `<context>/<script>` lookups and context
//! listings try it first, then fall through to today's multi-root chain
//! (sloth install root before the dotfiles tree, `dispatch::resolve_script`
//! and `dispatch::list_scripts_path` semantics). Unset = byte-identical
//! current behavior. A set-but-missing directory is ignored (no error), so
//! resolution degrades to the current chain exactly as an unset variable
//! would.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The root order scripts are looked up in, strongest first.
///
/// `dispatch::resolve_script` checks the dotfiles tree before the core tree
/// but lets the core assignment overwrite it (core wins on collision), so
/// the effective lookup order is **sloth root, then dotfiles tree**; a
/// `DOT_SCRIPTS_DIR` override is tried before both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptsDirs {
    /// The `DOT_SCRIPTS_DIR` override — searched before both default roots.
    pub scripts_dir: Option<PathBuf>,
    /// The sloth install/dotfiles root (scripts under `<root>/scripts`).
    pub sloth_path: Option<PathBuf>,
    /// The user dotfiles tree (scripts under `<root>/scripts`).
    pub dotfiles_path: Option<PathBuf>,
}

/// Collect the scripts roots in search order (`D3`).
///
/// - `dot_scripts_dir` — the raw `DOT_SCRIPTS_DIR` env value, if set.
/// - `sloth_path`/`dotfiles_path` — the resolved install roots (unit 02's
///   `resolve_sloth_path` output and `DOTFILES_PATH`).
///
/// A set `DOT_SCRIPTS_DIR` is kept only when it is an existing directory;
/// a set-but-missing value degrades silently to today's chain.
pub fn resolve_scripts_dir(
    dot_scripts_dir: Option<&Path>,
    sloth_path: Option<&Path>,
    dotfiles_path: Option<&Path>,
) -> ScriptsDirs {
    let scripts_dir = dot_scripts_dir
        .filter(|d| d.is_dir())
        .map(<Path as ToOwned>::to_owned);
    ScriptsDirs {
        scripts_dir,
        sloth_path: sloth_path.map(Path::to_path_buf),
        dotfiles_path: dotfiles_path.map(Path::to_path_buf),
    }
}

/// Resolve `[<context>] <script>` (or a bare `<context>` listing root)
/// against the collected roots in D3 order: the override first, then the
/// sloth root, then the dotfiles tree.
///
/// `context` is `None` for root-level script names (`scripts/<name>` shape
/// is not part of the discovery contract — the caller passes `Some`).
/// Returns the root the entry was found under plus its full path, or `None`
/// when no root carries it.
pub fn resolved_scripts_dirs(
    dirs: &ScriptsDirs,
    context: &str,
    script: &str,
) -> Option<(PathBuf, PathBuf)> {
    for root in [&dirs.scripts_dir, &dirs.sloth_path, &dirs.dotfiles_path]
        .into_iter()
        .flatten()
    {
        let full = root.join("scripts").join(context).join(script);
        if full.exists() {
            return Some((root.clone(), full));
        }
    }
    None
}

/// Parse `DOT_UP_EXTENSIONS` (D4): split on commas and whitespace, empty
/// entries dropped, order preserved. `None` = unset/empty = no filter
/// (today's behavior).
pub fn up_extensions(value: Option<&OsString>) -> Option<Vec<String>> {
    let value = value?;
    let parsed: Vec<String> = value
        .to_string_lossy()
        .split([',', ' ', '\t', '\n', '\r'])
        .filter(|entry| !entry.is_empty())
        .map(<str>::to_string)
        .collect();
    (!parsed.is_empty()).then_some(parsed)
}
