//! Build script: materialize the muted bundle (`scripts/` + `shell/`, repo
//! root — the worktree root two levels up from this crate) under
//! `$OUT_DIR/bundle` and emit the declared file count for the lib crate.
//!
//! "Muted": only regular files are embedded — symlinks and special entries
//! are skipped, so the bundle reproduces the dispatch-visible tree
//! (extraction parity, AC8). Cargo's `OUT_DIR` fingerprinting means a
//! bundle-relevant edit does not by itself re-run this script; touch the
//! build script (or `cargo clean -p sloth-lib`) after changing the bundled
//! trees. The cargo env var `SLOTH_BUNDLE_REBUILD=1` forces a re-walk.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() -> io::Result<()> {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set"));
    // Crate dir is rust/crates/sloth-lib; the repo root is three levels up.
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .expect("sloth-lib lives at rust/crates/sloth-lib");

    let scripts = repo_root.join("scripts");
    let shell = repo_root.join("shell");
    println!("cargo:rerun-if-env-changed=SLOTH_BUNDLE_REBUILD");
    println!("cargo:rerun-if-changed=build.rs");
    // Directory-level watches: cargo tracks new files inside watched dirs.
    println!("cargo:rerun-if-changed={}", scripts.display());
    println!("cargo:rerun-if-changed={}", shell.display());

    let count = match materialize(&out_dir, &[&scripts, &shell]) {
        Ok(report) => report,
        // A missing tree fails the build loudly — bundling is compile-time
        // and the repo always carries both trees.
        Err(err) => panic!("sloth-lib bundle build failed: {err}"),
    };

    println!(
        "cargo:rustc-env=BUNDLE_DECLARED_FILE_COUNT_FROM_BUILD={}",
        count.total
    );
    // Modes ledger: `path<TAB>octal-mode` per file, sorted by path —
    // include_str!'d by the lib so extraction can restore exec bits
    // (include_dir embeds content only, no permissions metadata).
    let mut ledger = String::new();
    for (relative, mode) in &count.modes {
        ledger.push_str(&format!("{}\t{:o}\n", relative.display(), mode));
    }
    let ledger_path = out_dir.join("bundle_modes.txt");
    fs::write(&ledger_path, ledger)?;
    println!("cargo:rerun-if-changed={}", ledger_path.display());
    Ok(())
}

/// Per-run materialization outcome.
struct Materialize {
    total: u32,
    /// Bundle-relative path → unix mode, sorted by path (BTreeMap).
    modes: std::collections::BTreeMap<PathBuf, u32>,
}

/// Copy `trees` into `<out_dir>/bundle/<tree-name>/…`, regular files only,
/// preserving permissions; returns the file count and the modes ledger.
fn materialize(out_dir: &Path, trees: &[&Path]) -> io::Result<Materialize> {
    let bundle_root = out_dir.join("bundle");
    if bundle_root.exists() {
        fs::remove_dir_all(&bundle_root)?;
    }
    fs::create_dir_all(&bundle_root)?;

    let mut result = Materialize {
        total: 0,
        modes: std::collections::BTreeMap::new(),
    };
    for tree in trees {
        let name = tree
            .file_name()
            .expect("bundle trees have file names")
            .to_os_string();
        let target_root = bundle_root.join(&name);
        fs::create_dir_all(&target_root)?;
        result.total += copy_tree(tree, &target_root, &bundle_root, &mut result.modes)?;
    }
    Ok(result)
}

/// Recursively copy `src` → `dst` (regular files only), preserving unix
/// permissions, skipping symlinks and special entries. `bundle_root` keys
/// the modes ledger by path-relative-to-bundle.
fn copy_tree(
    src: &Path,
    dst: &Path,
    bundle_root: &Path,
    modes: &mut std::collections::BTreeMap<PathBuf, u32>,
) -> io::Result<u32> {
    let mut copied: u32 = 0;
    let mut entries: Vec<PathBuf> = fs::read_dir(src)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .collect();
    entries.sort_unstable();

    for path in entries {
        let meta = fs::symlink_metadata(&path)?;
        let file_type = meta.file_type();
        if file_type.is_symlink() {
            continue;
        }
        let target = dst.join(path.file_name().expect("dir entries have names"));
        if file_type.is_dir() {
            fs::create_dir_all(&target)?;
            copied += copy_tree(&path, &target, bundle_root, modes)?;
        } else if file_type.is_file() {
            fs::copy(&path, &target)?;
            copy_permissions(&meta, &target)?;
            let relative = target
                .strip_prefix(bundle_root)
                .expect("copy targets live under the bundle root");
            modes.insert(relative.to_path_buf(), mode_of(&meta));
            copied += 1;
        }
        // Other entry kinds (fifo, socket…) are skipped.
    }
    Ok(copied)
}

/// The canonical bundle mode: any exec bit (0o111) → 0o755, otherwise 0o644.
/// The checkout's own mode is umask-dependent (a developer's 0664/0775 vs CI's
/// 0644/0755), so the bundle contract must not copy it verbatim — the bundled
/// tree's behaviour only depends on "is this file executable".
#[cfg(unix)]
fn mode_of(meta: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    if meta.permissions().mode() & 0o111 != 0 {
        0o755
    } else {
        0o644
    }
}

#[cfg(not(unix))]
fn mode_of(_meta: &fs::Metadata) -> u32 {
    0o644
}

#[cfg(unix)]
fn copy_permissions(meta: &fs::Metadata, target: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(target, fs::Permissions::from_mode(mode_of(meta)))
}

#[cfg(not(unix))]
fn copy_permissions(_meta: &fs::Metadata, _target: &Path) -> io::Result<()> {
    Ok(())
}
