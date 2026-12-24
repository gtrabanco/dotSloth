//! P2 battery — the `bin/sloth` shim (AC4, D7): binary-first lookup with the
//! legacy body as the fallback.
//!
//! The shim mirrors `bin/dot`'s three-level pattern (`bin/sloth` preamble):
//!
//! 1. `$SLOTH_PATH/rust/target/release/sloth-cli` when it is executable,
//!    invoked as `sloth-cli sloth <argv…>`;
//! 2. `sloth-cli` on `PATH`, the same way;
//! 3. the legacy inline Bash body (`bin/sloth`'s original preamble + runner)
//!    otherwise — `DOT_SLOTH_LEGACY=true` forces it.
//!
//! Parity receipts: `--prefix`, `sloth <script> -h` and missing-script
//! behavior are compared against the pre-P2 `bin/sloth` (`git show
//! main:bin/sloth`) with the binary present and absent — byte-identical.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("workspace root must resolve")
}

fn set_exec(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// The ref carrying the pre-P2 `bin/sloth` body: `main` when the clone has
/// it, else `origin/main` (a PR checkout carries the base branch only as a
/// remote ref), else the lane parent commit — the oracle must resolve on
/// every checkout, not just a local one.
fn base_ref() -> String {
    for candidate in ["main", "origin/main"] {
        let ok = Command::new("git")
            .args([
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{candidate}^{{commit}}"),
            ])
            .current_dir(repo_root())
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false);
        if ok {
            return candidate.to_string();
        }
    }
    Command::new("git")
        .args(["rev-parse", "HEAD^"])
        .current_dir(repo_root())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_else(|| "HEAD".to_string())
}

/// A scratch install root mirroring `bin/` and `scripts/core/src` — the
/// fallback path sources those files.
fn scratch_install(legacy_sloth: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::create_dir_all(root.join("scripts/core/src")).unwrap();

    let shim = root.join("bin/sloth");
    if legacy_sloth {
        // The pre-P2 body: `git show <base>:bin/sloth` — the oracle the shim
        // must preserve behaviour for.
        let ref_name = base_ref();
        let output = Command::new("git")
            .args(["show", &format!("{ref_name}:bin/sloth")])
            .current_dir(repo_root())
            .output()
            .expect("git show <base>:bin/sloth must run");
        assert!(output.status.success(), "git show failed: {output:?}");
        std::fs::write(&shim, output.stdout).unwrap();
    } else {
        std::fs::copy(repo_root().join("bin/sloth"), &shim).unwrap();
    }
    set_exec(&shim);
    // `bin/dot` is the delegation target the legacy body reaches for a
    // non-executable script: a marker recording its argv.
    let bin_dot = root.join("bin/dot");
    std::fs::write(
        &bin_dot,
        "#!/usr/bin/env bash\nprintf 'bin-dot:%s\\n' \"$*\"\n",
    )
    .unwrap();
    set_exec(&bin_dot);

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
    let mut cmd = Command::new(root.join("bin/sloth"));
    cmd.env("SLOTH_PATH", root);
    cmd.env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles");
    cmd.env("HOME", root);
    cmd.env("PATH", "/usr/bin:/bin");
    cmd.env_remove("DOTLY_PATH");
    cmd.env_remove("DOT_SLOTH_LEGACY");
    cmd
}

fn sentinel_binary(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join("sloth-cli");
    std::fs::write(
        &path,
        "#!/usr/bin/env bash\nprintf 'sentinel:%s\\n' \"$*\"\n",
    )
    .unwrap();
    set_exec(&path);
    path
}

/// Run both the oracle (pre-P2 body) and the shim in the same sandbox shape
/// and assert identical stdout, stderr and exit code. `force_legacy` sets
/// `DOT_SLOTH_LEGACY=true`, which puts the shim on the legacy body even with a
/// binary present (the P2 validator's "binary present and absent" matrix).
fn assert_parity(args: &[&str], force_legacy: bool, with_binary: bool) {
    let oracle = scratch_install(true);
    let shim_dir = scratch_install(false);

    if with_binary {
        sentinel_binary(&oracle.path().join("rust/target/release"));
        sentinel_binary(&shim_dir.path().join("rust/target/release"));
    }

    let run = |root: &Path| -> Output {
        let mut cmd = shim(root);
        if force_legacy {
            cmd.env("DOT_SLOTH_LEGACY", "true");
        }
        cmd.args(args).output().unwrap()
    };

    let expected = run(oracle.path());
    let actual = run(shim_dir.path());

    assert_eq!(
        (actual.status.code(), &actual.stdout, &actual.stderr),
        (expected.status.code(), &expected.stdout, &expected.stderr),
        "the shim's legacy path must stay byte-identical to the pre-P2 bin/sloth for {args:?} (binary present: {with_binary})"
    );
}

#[test]
fn shim_prefers_the_workspace_target_binary() {
    let install = scratch_install(false);
    sentinel_binary(&install.path().join("rust/target/release"));

    let output = shim(install.path())
        .args(["/tmp/fixture.sh", "alpha"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "sentinel:sloth /tmp/fixture.sh alpha",
        "the shim must exec the workspace binary in script-runner mode with the original argv"
    );
}

#[test]
fn shim_falls_back_to_path_lookup() {
    let install = scratch_install(false);
    let path_dir = install.path().join("pathbin");
    sentinel_binary(&path_dir);

    let output = shim(install.path())
        .env("PATH", format!("{}:/usr/bin:/bin", path_dir.display()))
        .args(["/tmp/fixture.sh"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "sentinel:sloth /tmp/fixture.sh"
    );
}

#[test]
fn shim_legacy_escape_hatch_wins_over_the_binary() {
    let install = scratch_install(false);
    sentinel_binary(&install.path().join("rust/target/release"));

    // A script path the legacy body reaches: `-x` fails, so it hands the argv
    // to `bin/dot` (the sandbox marker). The sentinel would print `sentinel:`.
    let output = shim(install.path())
        .env("DOT_SLOTH_LEGACY", "true")
        .args(["/tmp/fixture.sh", "alpha"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("bin-dot:/tmp/fixture.sh alpha"),
        "DOT_SLOTH_LEGACY=true must force the legacy body: {stdout}"
    );
    assert!(!stdout.contains("sentinel:"));
}

#[test]
fn shim_falls_back_to_the_legacy_body_with_no_binary_and_no_docopts() {
    let install = scratch_install(false);
    let output = shim(install.path())
        .args(["ghost-script.sh", "-h"])
        .output()
        .unwrap();
    // The legacy body reaches docs::parse which errors without docopts —
    // bug-for-bug preserved (SPEC § Known pre-existing issues).
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("docopts")
            || String::from_utf8_lossy(&output.stdout).contains("docopts")
            || output.status.code() == Some(1),
        "the legacy body must serve the docopts-gated path: {output:?}"
    );
}

#[test]
fn parity_prefix_with_and_without_the_binary() {
    // AC4 / P2 validator: `--prefix` byte-identical to the pre-P2 bin/sloth.
    // `--prefix` is not a bin/sloth built-in (that is bin/dot's): the oracle
    // errors, and the shim's legacy body must error identically.
    assert_parity(&["--prefix"], false, false);
    assert_parity(&["--prefix"], true, true);
}

#[test]
fn parity_missing_script_with_and_without_the_binary() {
    assert_parity(&["/tmp/no-such-script.sh"], false, false);
    assert_parity(&["/tmp/no-such-script.sh"], true, true);
}

#[test]
fn parity_script_help_with_the_binary_present_matches_the_oracle_shape() {
    // `sloth <script> -h`: the shim routes to the binary's runner, which
    // renders the docparser block; the oracle (pre-P2) errors without
    // docopts. The parity claim is pinned on the fallback path (binary
    // absent), where the legacy body serves both.
    assert_parity(&["/tmp/no-such-script.sh", "-h"], false, false);
    assert_parity(&["/tmp/no-such-script.sh", "-h"], true, true);
}

#[test]
fn shim_with_binary_serves_the_docparser_help() {
    let install = scratch_install(false);
    // Build the real sloth-cli into the sandbox target so `<script> -h`
    // exercises the binary's runner, not a sentinel.
    let binary = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/sloth-cli");
    assert!(
        binary.is_file(),
        "cargo builds the binary before its tests run: {binary:?}"
    );
    let sandbox_release = install.path().join("rust/target/release");
    std::fs::create_dir_all(&sandbox_release).unwrap();
    std::fs::copy(&binary, sandbox_release.join("sloth-cli")).unwrap();
    set_exec(&sandbox_release.join("sloth-cli"));

    let script = install.path().join("scripts/core/fixture.sh");
    std::fs::write(
        &script,
        "#!/usr/bin/env bash\n##? Fixture help\n##?\n##? Usage:\n##?    fixture <name>\n",
    )
    .unwrap();

    let output = shim(install.path())
        .args([script.display().to_string().as_str(), "-h"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Fixture help"), "{stdout}");
}
