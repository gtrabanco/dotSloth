use dot_cli::resolve_sloth_path;

fn write_script(tree: &std::path::Path, rel: &str, exec: bool) -> std::path::PathBuf {
    let path = tree.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "#!/usr/bin/env bash\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perm = if exec { 0o755 } else { 0o644 };
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(perm)).unwrap();
    }
    path
}

fn write_marker(tree: &std::path::Path, rel: &str) {
    let path = tree.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "placeholder\n").unwrap();
}

#[test]
fn sloth_path_env_wins_when_valid() {
    let sloth = tempfile::tempdir().unwrap();
    write_marker(sloth.path(), "bin/dot");
    let dirs = tempfile::tempdir().unwrap();
    let cwd = std::env::current_dir().unwrap();

    let resolved = resolve_sloth_path(
        Some(sloth.path()),
        None,
        Some(dirs.path()),
        &cwd.join("nonexistent-bin-dir"),
    )
    .unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(sloth.path())
    );
}

#[test]
fn valid_dotly_path_used_when_sloth_path_unset_or_invalid() {
    let sloth = tempfile::tempdir().unwrap();
    write_marker(sloth.path(), "bin/dot");
    let dirs = tempfile::tempdir().unwrap();
    let cwd = std::env::current_dir().unwrap();

    // Unset SLOTH_PATH, DOTLY_PATH set to a valid install.
    let resolved = resolve_sloth_path(None, Some(sloth.path()), Some(dirs.path()), &cwd).unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(sloth.path())
    );

    // SLOTH_PATH set but not a directory → DOTLY_PATH is consulted.
    let missing = sloth.path().join("no-such-dir");
    let resolved =
        resolve_sloth_path(Some(&missing), Some(sloth.path()), Some(dirs.path()), &cwd).unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(sloth.path())
    );
}

#[test]
fn derive_from_cwd_bin_dot_when_no_env() {
    let sloth = tempfile::tempdir().unwrap();
    write_marker(sloth.path(), "bin/dot");
    let dirs = tempfile::tempdir().unwrap();

    // From the install root itself.
    let resolved = resolve_sloth_path(None, None, Some(dirs.path()), sloth.path()).unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(sloth.path())
    );

    // From a nested working dir under the install root.
    let nested = write_script(sloth.path(), "scripts/core/anything", true);
    let cwd = nested.parent().unwrap().to_path_buf();
    let resolved = resolve_sloth_path(None, None, Some(dirs.path()), &cwd).unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(sloth.path())
    );
}

#[test]
fn derive_from_cwd_requires_bin_dot_marker() {
    let plain = tempfile::tempdir().unwrap();
    let dirs = tempfile::tempdir().unwrap();

    let resolved = resolve_sloth_path(None, None, Some(dirs.path()), plain.path());
    assert!(matches!(resolved, Ok(None) | Err(_)));
}

#[test]
fn derive_from_scripts_src_library_directory() {
    // The dispatch path: dot scripts run with cwd = scripts/<context>/src
    // (dot::get_script_path semantics) — walk up to the tree that owns
    // scripts/core/src.
    let sloth = tempfile::tempdir().unwrap();
    write_marker(sloth.path(), "bin/dot");
    write_marker(sloth.path(), "scripts/core/src/_main.sh");
    let dirs = tempfile::tempdir().unwrap();

    let resolved = resolve_sloth_path(
        None,
        None,
        Some(dirs.path()),
        &sloth.path().join("scripts/core/src"),
    )
    .unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(sloth.path())
    );
}

#[test]
fn dotfiles_scripts_hint_enables_cwd_derivation() {
    // A bare directory holding scripts/ is a dotfiles checkout, not an
    // install — no bin/dot marker is required.
    let dotfiles = tempfile::tempdir().unwrap();
    write_script(dotfiles.path(), "scripts/git/status", true);
    let dirs = tempfile::tempdir().unwrap();

    let resolved = resolve_sloth_path(None, None, Some(dirs.path()), dotfiles.path()).unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(dotfiles.path())
    );
}

#[test]
fn derivation_walks_to_nearest_owned_root() {
    // Uniform rule: from any cwd below it, the nearest directory owning
    // bin/dot or a scripts tree is the resolved root — same answer from the
    // checkout root or from a nested scripts subtree.
    let dotfiles = tempfile::tempdir().unwrap();
    write_script(dotfiles.path(), "scripts/git/src/lib", false);
    let dirs = tempfile::tempdir().unwrap();

    let resolved = resolve_sloth_path(
        None,
        None,
        Some(dirs.path()),
        &dotfiles.path().join("scripts/git/src"),
    )
    .unwrap();
    assert_eq!(
        resolved.as_ref().map(|r| r.sloth_path.as_path()),
        Some(dotfiles.path())
    );
}

#[test]
fn nothing_resolvable_is_none() {
    let tmp = tempfile::tempdir().unwrap();
    let resolved = resolve_sloth_path(
        None,
        None,
        Some(tmp.path().join("missing-dir").as_path()),
        tmp.path(),
    );
    assert!(matches!(resolved, Ok(None) | Err(_)));
}

#[test]
fn resolution_fails_without_any_install() {
    let tmp = tempfile::tempdir().unwrap();
    let resolved = resolve_sloth_path(None, None, Some(tmp.path()), &tmp.path().join("bin"));
    assert!(resolved.is_err()); // nothing derivable anywhere
}
