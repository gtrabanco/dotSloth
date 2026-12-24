//! Bundle surface ([`Bundle`]) — the runtime view over the compile-time
//! bundle: the embedded tree, its manifest (path, mode, sha256 per file),
//! the [`extract`] writer and the bundled-tree lookup.
//!
//! "Muted" = symlinks and other non-regular files are excluded at bundle
//! build time (`build.rs` walks the repo trees skipping them), so the
//! embedded and extracted trees only ever carry regular files. Extraction
//! is therefore exact and dispatch sees the same entries the build served
//! (AC8). The bundle manifest is the contract the release/distribution unit
//! consumes (D2). Unix modes ride a build-emitted ledger
//! (`path<TAB>octal`), because include_dir embeds contents but not
//! permissions.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use include_dir::Dir;

use crate::BUNDLE;
use crate::BUNDLE_MODES_TEXT;

/// One manifest row: bundle-relative path, unix mode, content digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestRow {
    /// Path inside the bundle, e.g. `scripts/core/lint`.
    pub path: String,
    /// Unix mode as an integer (0o755 = 493); 0 when not on unix.
    pub mode: u32,
    /// SHA-256 of the embedded bytes, lowercase hex.
    pub sha256: String,
}

/// The embedded trees rooted at their bundle names.
pub struct Bundle;

impl Bundle {
    /// The compile-time bundle root (`scripts/` + `shell/` under it).
    #[must_use]
    pub fn dir() -> &'static Dir<'static> {
        &BUNDLE
    }

    /// File count the bundle build declared while materializing the tree.
    #[must_use]
    pub fn declared_file_count() -> u32 {
        std::env!("BUNDLE_DECLARED_FILE_COUNT_FROM_BUILD")
            .parse()
            .expect("build script emits a valid count")
    }

    /// Files actually embedded (recursive over the bundle tree) — the truth
    /// the manifest is computed from; tests assert it equals
    /// [`Bundle::declared_file_count`].
    #[must_use]
    pub fn file_count() -> usize {
        Self::all_files().len()
    }

    /// The bundled file at `path` (bundle-relative, e.g. `scripts/core/lint`),
    /// if present.
    #[must_use]
    pub fn get(path: &str) -> Option<&'static include_dir::File<'static>> {
        BUNDLE.get_file(path)
    }

    /// The modes ledger keyed by bundle-relative path (`build.rs` output).
    fn modes() -> BTreeMap<String, u32> {
        let mut map = BTreeMap::new();
        for line in BUNDLE_MODES_TEXT.lines() {
            if line.is_empty() {
                continue;
            }
            let Some((path, mode)) = line.split_once('\t') else {
                continue;
            };
            let Ok(mode) = u32::from_str_radix(mode, 8) else {
                continue;
            };
            map.insert(path.to_string(), mode);
        }
        map
    }

    /// The bundle manifest: one row per embedded file (path, unix mode,
    /// sha256), sorted by path — the release unit's contract surface
    /// (D2, AC8).
    #[must_use]
    pub fn manifest() -> Vec<ManifestRow> {
        let modes = Self::modes();
        let mut rows: Vec<ManifestRow> = Self::all_files()
            .into_iter()
            .map(|file| {
                let path = file.path().display().to_string();
                let mode = modes.get(&path).copied().unwrap_or(0o644);
                ManifestRow {
                    path,
                    mode,
                    sha256: sha256_hex(file.contents()),
                }
            })
            .collect();
        rows.sort_by(|a, b| a.path.cmp(&b.path));
        rows
    }

    /// Every embedded file, depth-first (include_dir's `Dir::files()` lists
    /// one directory's own files only).
    fn all_files() -> Vec<&'static include_dir::File<'static>> {
        fn walk<'a>(dir: &Dir<'a>, out: &mut Vec<&'a include_dir::File<'a>>) {
            out.extend(dir.files());
            for sub in dir.dirs() {
                walk(sub, out);
            }
        }
        let mut files = Vec::new();
        walk(&BUNDLE, &mut files);
        files
    }
}

/// SHA-256 as lowercase hex.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

/// Extract the whole bundle under `root` (D2's install/update-time write).
///
/// - `scripts/<context>/<script>` and `shell/<tree>/<file>` are recreated;
/// - directories are created as needed; files are written byte-exact with
///   the ledger's mode (exec bits restored);
/// - **idempotent**: an identical existing file (same content and mode) is
///   skipped; the written/skipped counters are returned;
/// - a conflicting non-regular entry at a target path is replaced.
pub fn extract(root: &Path) -> io::Result<ExtractReport> {
    let mut report = ExtractReport::default();
    let modes = Bundle::modes();
    extract_dir(&BUNDLE, root, &modes, &mut report)?;
    Ok(report)
}

/// Idempotent-extraction counters.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ExtractReport {
    /// Files (re)written byte-exact.
    pub written: u64,
    /// Files skipped because an identical file already existed.
    pub skipped_identical: u64,
}

impl ExtractReport {
    /// Total files the extraction considered.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.written + self.skipped_identical
    }
}

fn extract_dir(
    dir: &Dir<'_>,
    root: &Path,
    modes: &BTreeMap<String, u32>,
    report: &mut ExtractReport,
) -> io::Result<()> {
    let dir_target = if dir.path().as_os_str().is_empty() {
        root.to_path_buf()
    } else {
        root.join(dir.path())
    };
    fs::create_dir_all(&dir_target)?;

    for file in dir.files() {
        let target = root.join(file.path());
        let bytes = file.contents();
        let desired_mode = modes
            .get(&file.path().display().to_string())
            .copied()
            .or_else(|| mode_of_path(&target))
            .unwrap_or(0o644);

        let identical = fs::metadata(&target).is_ok_and(|meta| {
            meta.is_file()
                && fs::read(&target).is_ok_and(|existing| existing == bytes)
                && mode_of_meta(&meta) == Some(desired_mode)
        });

        // A non-regular entry (symlink, fifo) at the target path is replaced
        // by the bundled regular file.
        if fs::symlink_metadata(&target).is_ok_and(|meta| !meta.is_file()) {
            fs::remove_file(&target)?;
        }

        if identical {
            report.skipped_identical += 1;
            continue;
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, bytes)?;
        set_mode(&target, desired_mode)?;
        report.written += 1;
    }

    for sub in dir.dirs() {
        extract_dir(sub, root, modes, report)?;
    }
    Ok(())
}

/// The current mode of an existing path, unix only.
#[cfg(unix)]
fn mode_of_path(path: &Path) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    fs::symlink_metadata(path)
        .ok()
        .map(|meta| meta.mode() & 0o777)
}

#[cfg(not(unix))]
fn mode_of_path(_path: &Path) -> Option<u32> {
    None
}

#[cfg(unix)]
fn mode_of_meta(meta: &fs::Metadata) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    Some(meta.mode() & 0o777)
}

#[cfg(not(unix))]
fn mode_of_meta(_meta: &fs::Metadata) -> Option<u32> {
    None
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) -> io::Result<()> {
    Ok(())
}

/// Bundled-tree lookup: the bytes the bundle carries at `relative`
/// (`scripts/<context>/<script>`), for dispatch fallback when the local
/// tree lacks the entry.
#[must_use]
pub fn bundled_path(relative: &Path) -> Option<&'static [u8]> {
    BUNDLE
        .get_file(relative.to_string_lossy().as_ref())
        .map(include_dir::File::contents)
}
