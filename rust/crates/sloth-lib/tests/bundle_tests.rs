//! AC8 / D2 — bundle + extraction battery.
//!
//! `build.rs` embeds the repo's `scripts/` + `shell/` trees muted (regular
//! files only) into the binary; the battery pins: manifest completeness
//! (count agreement), exec-bit preservation via the modes ledger, source
//! digest agreement, byte-exact extraction, idempotent re-extract, symlink
//! muting, and the bundled lookup helper.

use std::path::Path;

use sloth_lib::{Bundle, extract};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

fn repo_root() -> std::path::PathBuf {
    // CARGO_MANIFEST_DIR of the sloth-lib crate → repo root three levels up.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .expect("sloth-lib lives at rust/crates/sloth-lib")
}

#[test]
fn bundle_embeds_both_trees_with_count_agreement() {
    let embedded = Bundle::file_count();
    assert_eq!(
        embedded,
        Bundle::declared_file_count() as usize,
        "embedded file count must equal the build script's declared count"
    );
    // The repo's regular-file tree is what got embedded (muted walk).
    let expected = walk_regular_files(&repo_root().join("scripts")).len()
        + walk_regular_files(&repo_root().join("shell")).len();
    assert_eq!(embedded, expected, "bundle must carry the whole tree");

    let manifest = Bundle::manifest();
    assert_eq!(manifest.len(), embedded, "manifest covers every file");

    // Both bundle segments present with plausible shapes.
    assert!(
        Bundle::get("scripts/core/lint").is_some(),
        "core scripts bundled"
    );
    assert!(
        Bundle::get("shell/init.scripts").is_some() || {
            // shell/ carries its trees; spot-check any known file exists.
            Bundle::get("shell/exports.sh").is_some()
                || Bundle::manifest()
                    .iter()
                    .any(|row| row.path.starts_with("shell/"))
        }
    );
}

#[test]
fn manifest_hashes_match_embedded_content() {
    for row in Bundle::manifest() {
        let file = Bundle::get(&row.path).expect("manifest path exists in bundle");
        assert_eq!(
            row.sha256,
            sloth_lib::sha256_hex(file.contents()),
            "manifest digest stale for {}",
            row.path
        );
    }
}

#[test]
fn exec_bits_survive_the_bundle() {
    let modes: std::collections::HashMap<String, u32> = Bundle::manifest()
        .into_iter()
        .map(|row| (row.path, row.mode))
        .collect();

    if cfg!(unix) {
        // The bundle canonicalizes modes to 0755 (executable) / 0644 — the
        // checkout's own umask-dependent 0775/0664 must not leak into the
        // contract the release unit consumes.
        assert_eq!(modes.get("scripts/core/lint"), Some(&0o755));
        assert_eq!(modes.get("scripts/core/src/package.sh"), Some(&0o644));
        // Every dotSloth script flagged +x in the repo is +x in the ledger.
        for rel in ["scripts/core/install", "scripts/core/lint"] {
            let mode = modes[rel];
            assert_eq!(mode & 0o111, 0o111, "{rel} keeps its exec bits");
        }
    }
}

#[test]
fn extraction_reproduces_the_tree_byte_exact() {
    let root = tempfile::tempdir().unwrap();
    let report = extract(root.path()).unwrap();
    assert_eq!(
        report.total(),
        Bundle::file_count() as u64,
        "every bundled file extracted"
    );
    assert_eq!(report.written, report.total());

    // Spot content + mode parity for a script and a lib source.
    let lint = root.path().join("scripts/core/lint");
    let bundled = Bundle::get("scripts/core/lint").unwrap();
    assert_eq!(std::fs::read(&lint).unwrap(), bundled.contents());
    #[cfg(unix)]
    {
        let mode = std::fs::metadata(&lint).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755, "exec bits restored at extraction");
    }

    let pkg = root.path().join("scripts/core/src/package.sh");
    assert_eq!(
        std::fs::read(&pkg).unwrap(),
        Bundle::get("scripts/core/src/package.sh")
            .unwrap()
            .contents()
    );
}

#[test]
fn re_extract_is_idempotent() {
    let root = tempfile::tempdir().unwrap();
    let first = extract(root.path()).unwrap();
    let second = extract(root.path()).unwrap();
    assert_eq!(first.written, second.skipped_identical);
    assert_eq!(second.written, 0, "identical files skipped on re-extract");

    // A stale copy is refreshed.
    let lint = root.path().join("scripts/core/lint");
    std::fs::write(&lint, b"stale").unwrap();
    let third = extract(root.path()).unwrap();
    assert_eq!(third.written, 1, "only the stale file rewritten");
    assert_eq!(
        std::fs::read(&lint).unwrap(),
        Bundle::get("scripts/core/lint").unwrap().contents()
    );
}

#[test]
fn symlinks_are_muted_in_the_bundle() {
    // Repo symlinks (scripts/self → core, scripts/core/_main.sh → src/_main.sh
    // and friends) must not become bundle entries: the local tree serves them
    // through their targets and extraction must not write duplicates.
    let bundled: Vec<String> = Bundle::manifest().into_iter().map(|r| r.path).collect();
    assert!(
        !bundled.contains(&"scripts/self/install".to_string()),
        "symlinked tree scripts/self must not be re-embedded through its target"
    );

    for rel in [
        "scripts/self",
        "scripts/core/_main.sh",
        "scripts/package/uninstall",
    ] {
        let src = repo_root().join(rel);
        let meta = std::fs::symlink_metadata(&src).unwrap();
        assert!(
            meta.file_type().is_symlink(),
            "precondition: {rel} is a symlink in this repo"
        );
    }
}

#[test]
fn bundled_path_lookup_serves_missing_local_entries() {
    let hit = sloth_lib::bundled_path(Path::new("scripts/core/lint"));
    assert!(hit.is_some());
    assert_eq!(
        hit.unwrap(),
        Bundle::get("scripts/core/lint").unwrap().contents()
    );
    assert!(sloth_lib::bundled_path(Path::new("scripts/nope/missing")).is_none());
}

/// Regular files under `root`, repo-relative to `base`, sorted.
fn walk_regular_files(root: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = std::fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(entry.path());
            } else if meta.is_file() {
                out.push(entry.path());
            }
        }
    }
    out.sort();
    out.retain(|p| p.starts_with(root));
    out
}
