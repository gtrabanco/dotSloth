//! SLOTH_PATH resolution — the Rust port of the Bash `bin/dot` preamble
//! (bin/dot:9-38), behavior-identical for dot's own dispatch surface.
//!
//! Env precedence: a valid `SLOTH_PATH` directory wins; a set-but-invalid
//! `SLOTH_PATH` falls through to `DOTLY_PATH` exactly as the Bash
//! `[[ -z … || ! -d … ]]` condition does. With no usable env, the install is
//! derived from the working directory — the `realpath`/symlink-walk branch's
//! outcome — by walking up to a directory that owns `bin/dot` (a direct
//! `bin/dot` sibling covers cwd-at-root and cwd-inside-`bin`), `scripts/core`
//! or `scripts/core/src` (a dotfiles checkout under `realpath "${dot_path…
//! bin/dot}"`-style invocation owns a scripts tree), or a bare `scripts`
//! directory (the `${HOME}/.dotfiles/scripts` dotfiles hint). `DOTLY_PATH` is
//! a backward-compatibility alias for `SLOTH_PATH` (INV-017, `_main.sh`).

use std::path::{Path, PathBuf};

/// A resolved working location for `dot`'s own dispatch paths.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Resolution {
    /// The install/dotfiles root filesystem operations run against.
    pub sloth_path: PathBuf,
    /// Whether the value came from the environment (as opposed to cwd
    /// derivation).
    pub from_env: bool,
}

impl Resolution {
    /// Convenience constructor.
    fn new(sloth_path: PathBuf, from_env: bool) -> Self {
        Self {
            sloth_path,
            from_env,
        }
    }
}

impl PartialEq<Path> for Resolution {
    fn eq(&self, other: &Path) -> bool {
        self.sloth_path == other
    }
}

impl PartialEq<&Path> for Resolution {
    fn eq(&self, other: &&Path) -> bool {
        &self.sloth_path == other
    }
}

/// Root-candidate checks, strongest first: an install root carries `bin/dot`
/// (the entry point itself), a dotfiles checkout carries `scripts/core` (the
/// core script tree), and `${HOME}/.dotfiles`-style checkouts carry `scripts`.
fn owned_root(dir: &Path) -> bool {
    dir.join("bin/dot").exists()
        || dir.join("scripts/core").is_dir()
        || dir.join("scripts").is_dir()
}

/// Walk up from `start` to the nearest directory passing `check`, inclusive.
fn walk_up(start: &Path, check: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    let mut current = Some(start);
    while let Some(dir) = current {
        if check(dir) {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}

/// Resolve SLOTH_PATH with the Bash preamble's precedence.
///
/// `sloth_path`/`dotly_path` mirror the env values; `home_dotfiles` is the
/// `${HOME}/.dotfiles` default hint (`bin/dot:29-32`); `cwd` is the calling
/// process's working directory. Returns `None` when a *derivable* root exists
/// but carries no install marker, and `Err` when nothing resolves at all —
/// the shim/gate layer turns that into today's "Could not find the .Sloth
/// source code." error.
pub fn resolve_sloth_path(
    sloth_path: Option<&Path>,
    dotly_path: Option<&Path>,
    home_dotfiles: Option<&Path>,
    cwd: &Path,
) -> Result<Option<Resolution>, &'static str> {
    // 1. Env SLOTH_PATH when set and a real directory.
    if let Some(path) = sloth_path.filter(|p| p.is_dir()) {
        return Ok(Some(Resolution::new(path.to_path_buf(), true)));
    }

    // 2. DOTLY_PATH — the backward-compatibility alias.
    if let Some(path) = dotly_path.filter(|p| p.is_dir()) {
        return Ok(Some(Resolution::new(path.to_path_buf(), true)));
    }

    // 3. Derive from cwd: nearest owned root (install marker preference
    //    first, then the scripts-tree forms, then the dotfiles hint).
    let derived = walk_up(cwd, &|dir| dir.join("bin/dot").exists())
        .or_else(|| walk_up(cwd, &|dir| dir.join("scripts/core").is_dir()))
        .or_else(|| walk_up(cwd, &|dir| dir.join("scripts").is_dir()))
        .or_else(|| {
            home_dotfiles
                .filter(|d| d.join("scripts").is_dir())
                .map(Path::to_path_buf)
        });

    let Some(root) = derived else {
        return Err("Could not find the .Sloth source code.");
    };

    // A derived directory that owns nothing usable is not an install.
    if !owned_root(&root) {
        return Ok(None);
    }

    Ok(Some(Resolution::new(root, false)))
}
