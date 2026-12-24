//! P4 battery — `bin/dot` shim (A3 three-level lookup) and the completions
//! emitter (AC9), plus the AC5/AC9 integration evidence the unit doc records.
//!
//! Written before the implementation (tests-first): the `completions` module
//! and the `bin/dot` shim do not exist yet, so the run is red until P4 lands
//! them.
//!
//! The shim tests drive the real `bin/dot` from the repository checkout with
//! a scratch `SLOTH_PATH` copy (bin + scripts + a built `dot-cli` at the
//! workspace-target level) and pin the A3 contract:
//!
//! 1. `$SLOTH_PATH/rust/target/release/dot-cli` when present and executable;
//! 2. `dot-cli` on PATH;
//! 3. the legacy inline Bash body otherwise — byte-identical to today's
//!    `dot` (AC5).

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("workspace root must resolve")
}

fn release_bin() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/release/dot-cli")
        .canonicalize()
        .expect("cargo build --release must have produced dot-cli")
}

// Kept as the smoke proof that the workspace release binary exists for the
// shim's level-1 lookup; the sentinel binary makes the lookup itself exact.
#[test]
fn release_binary_exists_at_the_workspace_target() {
    let binary = release_bin();
    assert!(binary.is_file(), "{binary:?} must be a file");
}

/// A scratch install root that mirrors the repository's `bin/` and
/// `scripts/core/src` tree — the fallback path actually sources those files.
fn scratch_install() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::create_dir_all(root.join("scripts/core/src")).unwrap();

    // The shim and the legacy fallback body are the same file as today's
    // `bin/dot` (the fallback is the legacy inline path, A3).
    let shim = root.join("bin/dot");
    std::fs::copy(repo_root().join("bin/dot"), &shim).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    // The `_main.sh` source chain the legacy fallback loads: every library in
    // `scripts/core/src/` (the whole directory, so the chain resolves without
    // a per-file list to maintain).
    let src_root = repo_root().join("scripts/core/src");
    for entry in std::fs::read_dir(&src_root).unwrap().flatten() {
        if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            std::fs::copy(
                entry.path(),
                root.join("scripts/core/src").join(entry.file_name()),
            )
            .unwrap();
        }
    }
    dir
}

fn shim(root: &Path) -> Command {
    let mut cmd = Command::new(root.join("bin/dot"));
    cmd.env("SLOTH_PATH", root);
    cmd.env("DOTFILES_PATH", "/tmp/dot-cli-no-dotfiles");
    cmd.env("HOME", root);
    cmd.env_remove("DOTLY_PATH");
    cmd.env_remove("HOMEBREW_SLOTH");
    cmd
}

/// AC9 — `dot completions --shell bash` prints a parseable completion script.
#[test]
fn completions_bash_prints_parseable_script() {
    let output = Command::new(env!("CARGO_BIN_EXE_dot-cli"))
        .args(["completions", "--shell", "bash"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("_dot()"),
        "bash completion must define a completion function: {stdout}"
    );
    assert!(
        stdout.contains("complete "),
        "bash completion must register the function: {stdout}"
    );
    assert!(
        stdout.trim_end().ends_with('}') || stdout.contains("complete -F"),
        "bash completion must be a complete script: {stdout}"
    );
}

/// AC9 — `dot completions --shell zsh` exits 0 with non-empty stdout.
#[test]
fn completions_zsh_is_non_empty() {
    let output = Command::new(env!("CARGO_BIN_EXE_dot-cli"))
        .args(["completions", "--shell", "zsh"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        !stdout.trim().is_empty(),
        "zsh completion must not be empty"
    );
    assert!(
        stdout.contains("#compdef"),
        "zsh completion must carry the #compdef header: {stdout}"
    );
}

/// S3 — the three shells the issue names are accepted; fish is included.
#[test]
fn completions_accepts_bash_zsh_and_fish() {
    for shell in ["bash", "zsh", "fish"] {
        let output = Command::new(env!("CARGO_BIN_EXE_dot-cli"))
            .args(["completions", "--shell", shell])
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !output.stdout.is_empty(),
            "{shell} completion must not be empty"
        );
    }
}

/// A missing `--shell` is clap misuse: exit 2, no stdout.
#[test]
fn completions_requires_shell_value() {
    let output = Command::new(env!("CARGO_BIN_EXE_dot-cli"))
        .args(["completions"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(2),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A marker passed as argv proves which path served the call: the legacy
/// body hands an unknown context to its own dispatch (exit 1, "doesn't
/// exist"), while the workspace binary's `completions` subcommand answers
/// only through the shim. A sentinel binary makes the discrimination exact.
fn sentinel_binary(dir: &std::path::Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join("dot-cli");
    std::fs::write(
        &path,
        "#!/usr/bin/env bash\nprintf 'sentinel:%s\\n' \"$*\"\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

/// The shim prefers the workspace target binary (A3 level 1) and forwards
/// argv untouched.
#[test]
fn shim_prefers_workspace_target_binary() {
    let install = scratch_install();
    let binary = sentinel_binary(&install.path().join("rust/target/release"));
    let _ = binary;

    let output = shim(install.path())
        .env("PATH", "/usr/bin:/bin")
        .args(["core", "legacy.sh", "alpha", "beta"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "sentinel:core legacy.sh alpha beta",
        "the shim must exec the workspace binary with the original argv"
    );
}

/// A3 level 2 — with no workspace target binary, `dot-cli` on PATH is used.
#[test]
fn shim_falls_back_to_path_lookup() {
    let install = scratch_install();
    let path_dir = install.path().join("pathbin");
    sentinel_binary(&path_dir);

    let output = shim(install.path())
        .env("PATH", format!("{}:/usr/bin:/bin", path_dir.display()))
        .args(["core", "legacy.sh", "alpha"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "sentinel:core legacy.sh alpha"
    );
}

/// AC5 — with no binary on any lookup path the shim serves the legacy
/// inline path exactly: the same `doesn't exist` error and exit 1 the Bash
/// dispatch produced before the shim existed.
#[test]
fn shim_falls_back_to_legacy_inline_path() {
    let install = scratch_install();
    let output = shim(install.path())
        .env("PATH", "/usr/bin:/bin")
        .args(["ghost", "ghost"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "the legacy fallback must keep the missing-script exit code"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("<ghost / ghost> doesn't exist")
            || String::from_utf8_lossy(&output.stdout).contains("<ghost / ghost> doesn't exist"),
        "the legacy fallback must keep the missing-script error"
    );
}

/// AC5 — the legacy fallback serves `--prefix` as today (echo SLOTH_PATH).
#[test]
fn shim_legacy_fallback_serves_prefix() {
    let install = scratch_install();
    let output = shim(install.path())
        .env("PATH", "/usr/bin:/bin")
        .args(["--prefix"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        install.path().display().to_string(),
        "the legacy fallback must echo SLOTH_PATH"
    );
}

/// AC5 — the legacy fallback serves `-v` as today (version from git describe
/// or empty; the line always starts `.Sloth `).
#[test]
fn shim_legacy_fallback_serves_version() {
    let install = scratch_install();
    let output = shim(install.path())
        .env("PATH", "/usr/bin:/bin")
        .args(["-v"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.starts_with(".Sloth "),
        "-v must print the .Sloth line: {stdout}"
    );
}

/// The escape hatch forces the legacy path even when a binary is available
/// (the fallback battery's entry point).
#[test]
fn shim_legacy_escape_hatch_wins_over_target_binary() {
    let install = scratch_install();
    sentinel_binary(&install.path().join("rust/target/release"));

    let output = shim(install.path())
        .env("PATH", "/usr/bin:/bin")
        .env("DOT_DOT_CLI_LEGACY", "true")
        .args(["--prefix"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        install.path().display().to_string(),
        "the escape hatch must run the legacy body, not the sentinel"
    );
}
