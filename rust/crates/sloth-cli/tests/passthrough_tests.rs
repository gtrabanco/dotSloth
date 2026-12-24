//! P2 battery — `sloth dot` and `sloth up` side-pass (AC2, AC3, AC6; D3, D4,
//! D6).
//!
//! Written before the implementation (tests-first): `sloth_cli::passthrough`
//! does not exist yet, so the run is red until P2 lands the module.
//!
//! The battery pins three contracts against a `SLOTH_PATH=$PWD`-style
//! sandbox:
//!
//! - `sloth dot …` resolves through the D3 first-searched `DOT_SCRIPTS_DIR`
//!   chain and delegates to the install's own `bin/dot` with the argv
//!   untouched (A3 — the shim then picks the Rust `dot-cli` or its legacy
//!   body, so parity holds either way);
//! - `sloth up …` delegates through the sloth interpreter (D6) and, when
//!   `DOT_UP_EXTENSIONS` is set, passes the filtered kept list as
//!   `<package_managers>…` argv with unmatched entries warned on stderr (D4);
//! - `--split` rides the same argv pass-through.

use std::path::{Path, PathBuf};
use std::process::Command;

use sloth_cli::env_config::{resolve_scripts_dir, up_extensions};
use sloth_cli::passthrough::{UpFilter, delegation_env, dot_argv, up_argv, up_filter};

/// A marker bin: records its own argv and env into files and exits 0.
fn marker_bin(path: &Path, name: &str) -> PathBuf {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let bin = path.join(name);
    std::fs::write(
        &bin,
        format!(
            "#!/usr/bin/env bash\nprintf '%s\\n' \"$*\" > \"${{CAPTURE_DIR}}/{name}.argv\"\nprintf '%s\\n' \"${{SLOTH_PATH:-}}\" > \"${{CAPTURE_DIR}}/{name}.sloth_path\"\nprintf '%s\\n' \"${{DOT_SLOTH_LEGACY:-}}\" > \"${{CAPTURE_DIR}}/{name}.legacy\"\nexit 0\n"
        ),
    )
    .unwrap();
    set_exec(&bin);
    bin
}

fn set_exec(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn touch_exec(path: &Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, "#!/usr/bin/env bash\nexit 0\n").unwrap();
    set_exec(path);
}

/// A sandbox install root owning a marker `bin/dot`, a marker `bin/sloth`, a
/// `bin/up`, plus a package-manager fixture tree (`scripts/package/*`).
struct Sandbox {
    root: tempfile::TempDir,
    capture: tempfile::TempDir,
}

fn sandbox() -> Sandbox {
    let root = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    let r = root.path();
    std::fs::create_dir_all(r.join("bin")).unwrap();
    std::fs::create_dir_all(r.join("scripts/package")).unwrap();

    // The up engine marker: `sloth up` must reach this file through the sloth
    // interpreter (`bin/sloth bin/up <args…>`) — D6.
    marker_bin(&r.join("bin"), "up");
    // `bin/dot` is a marker that records the delegated argv.
    marker_bin(&r.join("bin"), "dot");
    // `bin/sloth` is the interpreter: record the legacy flag and the argv.
    marker_bin(&r.join("bin"), "sloth");

    // Package-manager registration tree (`scripts/package/<name>`), matching
    // the repo shape (`scripts/package/add`…).
    for name in ["add", "install", "update_all", "which", "cleanup", "dump"] {
        touch_exec(&r.join("scripts/package").join(name));
    }
    // Cargo/brew are package managers whose script files live deeper in the
    // real tree; the filter contract is "matching an existing
    // `scripts/package/<name>` file" per D4.
    touch_exec(&r.join("scripts/package/cargo"));
    touch_exec(&r.join("scripts/package/brew"));

    Sandbox { root, capture }
}

fn argv(tokens: &[&str]) -> Vec<String> {
    tokens.iter().map(|t| t.to_string()).collect()
}

// ------------------------------------------------------------ `sloth dot` --

#[test]
fn dot_argv_delegates_to_the_install_bin_dot_untouched() {
    let sb = sandbox();
    let argv = dot_argv(&argv(&["-v"]), sb.root.path());
    assert_eq!(
        argv,
        (sb.root.path().join("bin/dot"), vec!["-v".to_string()]),
        "sloth dot must exec the install's own bin/dot with argv untouched (A3)"
    );
}

#[test]
fn dot_argv_forwards_multi_token_argv_verbatim() {
    let sb = sandbox();
    let argv = dot_argv(&argv(&["core", "lint", "--names"]), sb.root.path());
    assert_eq!(
        argv.1,
        vec![
            "core".to_string(),
            "lint".to_string(),
            "--names".to_string()
        ]
    );
}

#[test]
fn dot_side_pass_runs_the_delegated_bin_dot() {
    let sb = sandbox();
    let (program, args) = dot_argv(&argv(&["--prefix"]), sb.root.path());
    let output = Command::new(&program)
        .args(&args)
        .env("SLOTH_PATH", sb.root.path())
        .env("DOTFILES_PATH", "/tmp/nope")
        .env("CAPTURE_DIR", sb.capture.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let captured = std::fs::read_to_string(sb.capture.path().join("dot.argv")).unwrap();
    assert_eq!(captured.trim(), "--prefix");
}

// --------------------------------------------------- env-config resolution --

#[test]
fn dot_scripts_dir_is_first_searched_for_script_lookup() {
    let sb = sandbox();
    let override_dir = tempfile::tempdir().unwrap();
    touch_exec(&override_dir.path().join("scripts/git/status"));

    let dirs = resolve_scripts_dir(Some(override_dir.path()), Some(sb.root.path()), None);
    let (root, full) = sloth_cli::env_config::resolved_scripts_dirs(&dirs, "git", "status")
        .expect("override must be searched first");
    assert_eq!(root, override_dir.path());
    assert_eq!(full, override_dir.path().join("scripts/git/status"));
}

#[test]
fn dot_scripts_dir_falls_through_when_fixture_absent() {
    let sb = sandbox();
    let override_dir = tempfile::tempdir().unwrap();
    touch_exec(&sb.root.path().join("scripts/git/status"));

    let dirs = resolve_scripts_dir(Some(override_dir.path()), Some(sb.root.path()), None);
    let (root, _) = sloth_cli::env_config::resolved_scripts_dirs(&dirs, "git", "status")
        .expect("fall-through must reach the sloth root");
    assert_eq!(root, sb.root.path());
}

// ------------------------------------------------------------- `sloth up` --

#[test]
fn up_argv_delegates_through_the_sloth_interpreter() {
    let sb = sandbox();
    let (program, args) = up_argv(&[], sb.root.path());
    assert_eq!(program, sb.root.path().join("bin/sloth"));
    assert_eq!(
        args,
        vec![sb.root.path().join("bin/up").display().to_string(),],
        "D6: up runs bin/up through the sloth interpreter"
    );
}

#[test]
fn up_argv_without_extensions_passes_no_extra_argv() {
    let sb = sandbox();
    let (_, args) = up_argv(&[], sb.root.path());
    assert_eq!(
        args.len(),
        1,
        "unset DOT_UP_EXTENSIONS keeps today's no-arg call"
    );
}

#[test]
fn up_filter_keeps_matching_entries_and_warns_unmatched() {
    let sb = sandbox();
    let entries = up_extensions(Some(&std::ffi::OsString::from("cargo,brew,ghost"))).unwrap();
    let filter = up_filter(&entries, &[sb.root.path().to_path_buf()]);
    assert_eq!(filter.kept, vec!["cargo".to_string(), "brew".to_string()]);
    assert_eq!(filter.warned, vec!["ghost".to_string()]);
}

#[test]
fn up_filter_kept_list_rides_as_package_managers_argv() {
    let sb = sandbox();
    let entries = up_extensions(Some(&std::ffi::OsString::from("cargo, ghost"))).unwrap();
    let filter = up_filter(&entries, &[sb.root.path().to_path_buf()]);
    let (program, args) = up_argv(&filter.kept, sb.root.path());
    assert_eq!(program, sb.root.path().join("bin/sloth"));
    assert_eq!(
        args,
        vec![
            sb.root.path().join("bin/up").display().to_string(),
            "cargo".to_string(),
        ],
        "D4: the kept list is `<package_managers>...` argv of bin/up"
    );
}

#[test]
fn up_split_rides_the_same_argv_pass_through() {
    let sb = sandbox();
    let argv = argv(&["--split", "cargo"]);
    let (program, args) = up_argv(&argv, sb.root.path());
    assert_eq!(program, sb.root.path().join("bin/sloth"));
    assert_eq!(
        args,
        vec![
            sb.root.path().join("bin/up").display().to_string(),
            "--split".to_string(),
            "cargo".to_string(),
        ]
    );
}

#[test]
fn up_filter_drops_nothing_when_every_entry_matches() {
    let sb = sandbox();
    let entries = up_extensions(Some(&std::ffi::OsString::from("cargo"))).unwrap();
    let filter = up_filter(&entries, &[sb.root.path().to_path_buf()]);
    assert_eq!(filter.kept, vec!["cargo".to_string()]);
    assert!(filter.warned.is_empty());
}

#[test]
fn up_filter_searches_every_root_in_order() {
    let root_a = tempfile::tempdir().unwrap();
    let root_b = tempfile::tempdir().unwrap();
    touch_exec(&root_a.path().join("scripts/package/cargo"));
    touch_exec(&root_b.path().join("scripts/package/brew"));

    let entries = up_extensions(Some(&std::ffi::OsString::from("cargo,brew"))).unwrap();
    let filter: UpFilter = up_filter(
        &entries,
        &[root_a.path().to_path_buf(), root_b.path().to_path_buf()],
    );
    assert_eq!(filter.kept, vec!["cargo".to_string(), "brew".to_string()]);
}

#[test]
fn up_argv_with_kept_list_builds_the_engine_call() {
    let sb = sandbox();
    let filter = up_filter(
        &up_extensions(Some(&std::ffi::OsString::from("cargo"))).unwrap(),
        &[sb.root.path().to_path_buf()],
    );
    let (program, args) = up_argv(&filter.kept, sb.root.path());
    assert_eq!(program, sb.root.path().join("bin/sloth"));
    assert_eq!(args[0], sb.root.path().join("bin/up").display().to_string());
    assert_eq!(&args[1..], &["cargo".to_string()]);
}

#[test]
fn delegation_env_carries_sloth_and_dotfiles_paths() {
    let sb = sandbox();
    let env = delegation_env(Some(sb.root.path()), Some(Path::new("/tmp/dotfiles")), None);
    assert_eq!(env.sloth_path, Some(sb.root.path().to_path_buf()));
    assert_eq!(env.dotly_path, Some(sb.root.path().to_path_buf()));
    assert_eq!(env.dotfiles_path, Some(PathBuf::from("/tmp/dotfiles")));
}

// ------------------------------------------------- CLI: AC2 + AC3 receipts ----

/// `sloth dot` end-to-end against a `SLOTH_PATH` sandbox carrying the real
/// `bin/dot` chain: the Rust binary's own `dot` path must match the Bash
/// `bin/dot` oracle byte-for-byte for the AC3 surfaces.
fn sloth_dot(sloth: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_sloth-cli"))
        .arg("dot")
        .args(args)
        .env("SLOTH_PATH", sloth)
        .env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles")
        .env("HOME", sloth)
        .env("PATH", "/usr/bin:/bin")
        .env_remove("DOTLY_PATH")
        .env_remove("DOT_SCRIPTS_DIR")
        .output()
        .unwrap()
}

/// Copy the repo's `bin/dot` + `scripts/core/src` into a scratch install so the
/// delegated `bin/dot` shim can resolve the real chain.
fn scratch_repo_install() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::create_dir_all(root.join("scripts/core/src")).unwrap();
    let shim = root.join("bin/dot");
    std::fs::copy(repo.join("bin/dot"), &shim).unwrap();
    set_exec(&shim);
    for entry in std::fs::read_dir(repo.join("scripts/core/src"))
        .unwrap()
        .flatten()
    {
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

#[test]
fn cli_dot_prefix_matches_the_bash_bin_dot_oracle() {
    // AC3: `sloth dot --prefix` output equals the Bash `bin/dot --prefix` output.
    let install = scratch_repo_install();
    let oracle = Command::new(install.path().join("bin/dot"))
        .arg("--prefix")
        .env("SLOTH_PATH", install.path())
        .env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles")
        .env("HOME", install.path())
        .env("PATH", "/usr/bin:/bin")
        .env_remove("DOTLY_PATH")
        .output()
        .unwrap();
    let actual = sloth_dot(install.path(), &["--prefix"]);
    assert_eq!(
        (actual.status.code(), &actual.stdout, &actual.stderr),
        (oracle.status.code(), &oracle.stdout, &oracle.stderr),
        "sloth dot --prefix must match the bin/dot oracle"
    );
}

#[test]
fn cli_dot_version_matches_the_bash_bin_dot_oracle() {
    let install = scratch_repo_install();
    let oracle = Command::new(install.path().join("bin/dot"))
        .arg("-v")
        .env("SLOTH_PATH", install.path())
        .env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles")
        .env("HOME", install.path())
        .env("PATH", "/usr/bin:/bin")
        .env_remove("DOTLY_PATH")
        .output()
        .unwrap();
    let actual = sloth_dot(install.path(), &["-v"]);
    assert_eq!(
        (actual.status.code(), &actual.stdout, &actual.stderr),
        (oracle.status.code(), &oracle.stdout, &oracle.stderr),
        "sloth dot -v must match the bin/dot oracle"
    );
}

#[test]
fn cli_dot_missing_script_matches_the_bash_oracle() {
    let install = scratch_repo_install();
    let oracle = Command::new(install.path().join("bin/dot"))
        .args(["ghost", "ghost"])
        .env("SLOTH_PATH", install.path())
        .env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles")
        .env("HOME", install.path())
        .env("PATH", "/usr/bin:/bin")
        .env_remove("DOTLY_PATH")
        .output()
        .unwrap();
    let actual = sloth_dot(install.path(), &["ghost", "ghost"]);
    assert_eq!(
        (actual.status.code(), &actual.stdout, &actual.stderr),
        (oracle.status.code(), &oracle.stdout, &oracle.stderr),
        "sloth dot <missing> must match the bin/dot oracle"
    );
}

#[test]
fn cli_dot_scripts_dir_override_resolves_first() {
    // AC2 first-searched binding (D3): the override tree's script runs.
    let install = scratch_repo_install();
    let override_dir = tempfile::tempdir().unwrap();
    touch_exec(&override_dir.path().join("scripts/custom/only-here"));
    std::fs::write(
        override_dir.path().join("scripts/custom/only-here"),
        "#!/usr/bin/env bash\necho \"override-ran:$*\"\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_sloth-cli"))
        .args(["dot", "custom", "only-here", "alpha", "beta"])
        .env("SLOTH_PATH", install.path())
        .env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles")
        .env("DOT_SCRIPTS_DIR", override_dir.path())
        .env("HOME", install.path())
        .env("PATH", "/usr/bin:/bin")
        .env_remove("DOTLY_PATH")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "override-ran:alpha beta"
    );
}

#[test]
fn cli_dot_scripts_dir_override_falls_through_to_the_chain() {
    // AC2 fall-through: a script the override lacks resolves through the
    // dotSloth chain as today (`bin/dot -v` is a built-in, always served).
    let install = scratch_repo_install();
    let override_dir = tempfile::tempdir().unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_sloth-cli"))
        .args(["dot", "-v"])
        .env("SLOTH_PATH", install.path())
        .env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles")
        .env("DOT_SCRIPTS_DIR", override_dir.path())
        .env("HOME", install.path())
        .env("PATH", "/usr/bin:/bin")
        .env_remove("DOTLY_PATH")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with(".Sloth "), "{stdout}");
}

// ----------------------------------------- unresolvable-install + help (R2/R3) ----

#[test]
fn cli_dot_unresolvable_install_matches_the_bin_dot_oracle() {
    // R2 (review attempt 1, AC2's unset-byte-identical on the failure branch):
    // with the install unresolvable, `sloth dot` equals the `bin/dot` oracle —
    // same wording (stdout), same exit code.
    let envs: &[(&str, Option<&str>)] = &[
        ("SLOTH_PATH", None),
        ("DOTLY_PATH", None),
        ("DOTFILES_PATH", None),
        ("HOME", None),
        ("PATH", Some("/usr/bin:/bin")),
    ];
    let sandbox = tempfile::tempdir().unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    let oracle = Command::new(repo.join("bin/dot"))
        .arg("core")
        .arg("version")
        .env_clear()
        .envs(envs.iter().filter_map(|(k, v)| v.map(|val| (*k, val))))
        .current_dir(sandbox.path())
        .output()
        .unwrap();
    let actual = Command::new(env!("CARGO_BIN_EXE_sloth-cli"))
        .args(["dot", "core", "version"])
        .env_clear()
        .envs(envs.iter().filter_map(|(k, v)| v.map(|val| (*k, val))))
        .current_dir(sandbox.path())
        .output()
        .unwrap();

    assert_eq!(oracle.status.code(), Some(1), "{oracle:?}");
    assert_eq!(
        (
            actual.status.code(),
            String::from_utf8_lossy(&actual.stdout),
            String::from_utf8_lossy(&actual.stderr)
        ),
        (
            oracle.status.code(),
            String::from_utf8_lossy(&oracle.stdout),
            String::from_utf8_lossy(&oracle.stderr)
        ),
        "sloth dot with no resolvable install must equal the bin/dot oracle byte-for-byte"
    );
    assert!(
        String::from_utf8_lossy(&actual.stdout).contains("Could not find the .Sloth source code."),
        "the bin/dot failure wording is the oracle: {actual:?}"
    );
}

#[test]
fn cli_help_subcommand_exits_zero_like_the_flags() {
    // R3 (review attempt 1, AC9-adjacent): clap's convention renders `help`/
    // `help <sub>` with exit 0, symmetric with `--help`.
    let cases: [&[&str]; 3] = [&["help"], &["help", "dot"], &["help", "self-update"]];
    for args in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_sloth-cli"))
            .args(args)
            .env_remove("SLOTH_PATH")
            .env_remove("DOTLY_PATH")
            .env_remove("DOTFILES_PATH")
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "`sloth {args:?}` must render help and exit 0: {output:?}"
        );
        assert!(
            !output.stdout.is_empty(),
            "`sloth {args:?}` must render a help body"
        );
    }
}
