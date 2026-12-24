//! AC2 / D3 / D4 — env-config battery.
//!
//! Covers the D3 first-searched binding (`resolve_scripts_dir` +
//! `resolved_scripts_dirs`) and the `DOT_UP_EXTENSIONS` parser (`up_extensions`).

use sloth_cli::env_config::{resolve_scripts_dir, resolved_scripts_dirs, up_extensions};

fn touch(tree: &std::path::Path, rel: &str) -> std::path::PathBuf {
    let path = tree.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "#!/usr/bin/env bash\n").unwrap();
    path
}

#[test]
fn override_is_searched_first() {
    let override_dir = tempfile::tempdir().unwrap();
    let sloth = tempfile::tempdir().unwrap();
    let dotfiles = tempfile::tempdir().unwrap();
    touch(override_dir.path(), "scripts/git/status");
    touch(sloth.path(), "scripts/git/status");

    let dirs = resolve_scripts_dir(
        Some(override_dir.path()),
        Some(sloth.path()),
        Some(dotfiles.path()),
    );
    assert_eq!(dirs.scripts_dir.as_deref(), Some(override_dir.path()));

    let (root, _full) = resolved_scripts_dirs(&dirs, "git", "status").unwrap();
    assert_eq!(root, override_dir.path());
}

#[test]
fn override_carries_scripts_the_defaults_lack() {
    let override_dir = tempfile::tempdir().unwrap();
    let sloth = tempfile::tempdir().unwrap();
    touch(override_dir.path(), "scripts/custom/only-here");

    let dirs = resolve_scripts_dir(Some(override_dir.path()), Some(sloth.path()), None);
    let (root, full) = resolved_scripts_dirs(&dirs, "custom", "only-here").unwrap();
    assert_eq!(root, override_dir.path());
    assert_eq!(full, override_dir.path().join("scripts/custom/only-here"));
}

#[test]
fn unset_falls_through_to_sloth_then_dotfiles() {
    let sloth = tempfile::tempdir().unwrap();
    let dotfiles = tempfile::tempdir().unwrap();
    touch(sloth.path(), "scripts/core/install");
    touch(dotfiles.path(), "scripts/core/install");

    let dirs = resolve_scripts_dir(None, Some(sloth.path()), Some(dotfiles.path()));
    assert_eq!(dirs.scripts_dir, None);

    // Core (sloth root) wins over the dotfiles tree — today's order.
    let (root, _full) = resolved_scripts_dirs(&dirs, "core", "install").unwrap();
    assert_eq!(root, sloth.path());

    // A script only in the dotfiles tree still resolves through the chain.
    touch(dotfiles.path(), "scripts/personal/mine");
    let (root, _full) = resolved_scripts_dirs(&dirs, "personal", "mine").unwrap();
    assert_eq!(root, dotfiles.path());
}

#[test]
fn missing_entry_in_all_roots_is_none() {
    let sloth = tempfile::tempdir().unwrap();
    let dirs = resolve_scripts_dir(None, Some(sloth.path()), None);
    assert_eq!(resolved_scripts_dirs(&dirs, "git", "nope"), None);
}

#[test]
fn set_but_missing_override_degrades_to_the_chain() {
    let sloth = tempfile::tempdir().unwrap();
    touch(sloth.path(), "scripts/core/install");
    let missing = sloth.path().join("no-such-override-dir");

    let dirs = resolve_scripts_dir(Some(&missing), Some(sloth.path()), None);
    assert_eq!(dirs.scripts_dir, None, "missing override is ignored");

    let (root, _full) = resolved_scripts_dirs(&dirs, "core", "install").unwrap();
    assert_eq!(root, sloth.path());
}

#[test]
fn unset_binding_is_byte_identical_to_today() {
    let dirs = resolve_scripts_dir(None, None, None);
    assert_eq!(
        dirs,
        sloth_cli::ScriptsDirs {
            scripts_dir: None,
            sloth_path: None,
            dotfiles_path: None,
        }
    );
    assert_eq!(resolved_scripts_dirs(&dirs, "git", "status"), None);
}

#[test]
fn up_extensions_parse() {
    assert_eq!(up_extensions(None), None, "unset = no filter");

    let empty: std::ffi::OsString = "".into();
    assert_eq!(up_extensions(Some(&empty)), None, "empty = no filter");

    let spaces: std::ffi::OsString = "   ".into();
    assert_eq!(
        up_extensions(Some(&spaces)),
        None,
        "whitespace-only = no filter"
    );

    let value: std::ffi::OsString = "cargo,brew,ghost".into();
    assert_eq!(
        up_extensions(Some(&value)),
        Some(vec![
            "cargo".to_string(),
            "brew".to_string(),
            "ghost".to_string()
        ])
    );

    let mixed: std::ffi::OsString = "cargo, brew  ghost".into();
    assert_eq!(
        up_extensions(Some(&mixed)),
        Some(vec![
            "cargo".to_string(),
            "brew".to_string(),
            "ghost".to_string()
        ])
    );

    let dotted: std::ffi::OsString = ",,cargo,,brew,,".into();
    assert_eq!(
        up_extensions(Some(&dotted)),
        Some(vec!["cargo".to_string(), "brew".to_string()]),
        "empty comma entries are dropped"
    );

    let newline: std::ffi::OsString = "cargo\nbrew".into();
    assert_eq!(
        up_extensions(Some(&newline)),
        Some(vec!["cargo".to_string(), "brew".to_string()])
    );
}
