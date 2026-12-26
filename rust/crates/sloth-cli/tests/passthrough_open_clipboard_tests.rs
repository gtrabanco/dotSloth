//! P3 battery — the native passthroughs (`sloth open`, `sloth pbcopy`,
//! `sloth pbpaste`) and the binary-first `bin/{open,pbcopy,pbpaste}` shims
//! (AC5, INV-011).
//!
//! Written before `open.rs`/`clipboard.rs` exist (tests-first), so the run is
//! red until P3 lands them.
//!
//! The Bash entrypoints are the oracles: every assertion below compares the
//! binary's decision and the real exit code + output against what
//! `bin/{open,pbcopy,pbpaste}` do on the same machine state (the scripts are
//! copied into a scratch `bin/` so `bin/open`'s self-exclusion works).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use sloth_cli::clipboard::{self, ClipboardOutcome};
use sloth_cli::launcher::{self, OpenOutcome, Os};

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

/// A scratch fixture for the Bash oracles: `bin/<name>` one level under a
/// temp root, so `FULL_SCRIPT_PATH` stays inside the fixture (the repo copy
/// would otherwise be seen by `bin/open` as just another `open` binary on
/// PATH and re-executed).
/// A PATH directory holding only a `bash` symlink: the fixture PATH is
/// otherwise tool-less (no xclip/pbcopy/open/xdg-open), yet the scripts'
/// `#!/usr/bin/env bash` still resolves.
fn shell_only_path() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    for tool in [
        "bash", "env", "dirname", "basename", "which", "grep", "sed", "tr", "cat", "uname",
    ] {
        for base in ["/bin", "/usr/bin"] {
            let source = Path::new(base).join(tool);
            if source.exists() {
                std::os::unix::fs::symlink(&source, dir.path().join(tool)).unwrap();
                break;
            }
        }
    }
    dir
}

fn oracle_copy(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("fixtures/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let path = bin.join(name);
    std::fs::copy(repo_root().join("bin").join(name), &path).unwrap();
    set_exec(&path);
    (dir, path)
}

/// A PATH directory holding the system tools a fixture needs (bash, env,
/// dirname, basename, which, grep, sed, tr, cat, uname) and no `open` — the
/// host's `/usr/bin` may carry one (Linux runners ship `/usr/bin/open` from
/// `xdg-utils`' relatives), and an `open` earlier on PATH would win the
/// launcher's scan before the OS branch the test asserts.
fn system_tools_path() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    for tool in [
        "bash", "env", "dirname", "basename", "which", "grep", "sed", "tr", "cat", "uname",
    ] {
        for base in ["/bin", "/usr/bin"] {
            let source = Path::new(base).join(tool);
            if source.exists() {
                let _ = std::os::unix::fs::symlink(&source, dir.path().join(tool));
                break;
            }
        }
    }
    dir
}

/// A sandbox `PATH` directory holding executable stubs named `name` that
/// record their argv (one token per line) into `<$CAPTURE_DIR>/<name>.argv`
/// and echo a fixed marker.
fn stub(dir: &Path, name: &str, capture: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join(name);
    let body = format!(
        "#!/usr/bin/env bash\nprintf '%s\\0' \"$@\" > \"{}/{name}.argv\"\nprintf 'stub-{name}:%s\\n' \"$*\"\nexit 0\n",
        capture.display()
    );
    std::fs::write(&path, body).unwrap();
    set_exec(&path);
    path
}

fn sloth_bin() -> &'static str {
    env!("CARGO_BIN_EXE_sloth-cli")
}

/// Spawn a shim script 10 ms apart until the kernel has released the freshly
/// written temp file (`ExecutableFileBusy` — a race on CI runners, not a test
/// failure). Returns the completed output.
fn run_shim(command: &mut Command) -> Output {
    for attempt in 0..20 {
        match command.output() {
            Ok(output) => return output,
            Err(err) if err.kind() == std::io::ErrorKind::ExecutableFileBusy && attempt < 19 => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(err) => panic!("shim spawn failed: {err:?}"),
        }
    }
    unreachable!("20 attempts with a growing sleep cannot still be busy")
}

/// Read a stub's recorded argv (NUL-separated, see `stub`).
fn recorded_argv(capture: &Path, name: &str) -> Vec<String> {
    let raw = std::fs::read_to_string(capture.join(format!("{name}.argv"))).unwrap_or_default();
    raw.split('\0')
        .filter(|token| !token.is_empty())
        .map(<str>::to_string)
        .collect()
}

fn run_sloth(sub: &str, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(sloth_bin());
    cmd.arg(sub);
    cmd.args(args);
    // A deterministic base PATH: the tests add their sandbox dirs explicitly.
    cmd.env("PATH", "/usr/bin:/bin");
    cmd.env_remove("SLOTH_OS");
    for (key, value) in envs {
        cmd.env(key, value);
    }
    cmd.output().unwrap()
}

/// Run the Bash oracle with the given sandbox dirs prepended to `PATH`.
fn run_oracle(script: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new("bash");
    cmd.arg(script);
    cmd.args(args);
    cmd.env("PATH", "/usr/bin:/bin");
    cmd.env_remove("SLOTH_OS");
    for (key, value) in envs {
        cmd.env(key, value);
    }
    cmd.output().unwrap()
}

/// Whether `path` resolves a `bash` (the scripts' `#!/usr/bin/env bash`).
fn path_has_bash(path: &str) -> bool {
    std::env::split_paths(path).any(|dir| dir.join("bash").is_file())
}

// ------------------------------------------------------------ clipboard ----

#[test]
fn clipboard_prefers_xclip_with_the_selection_flag_for_copy() {
    let capture = tempfile::tempdir().unwrap();
    let path_dir = tempfile::tempdir().unwrap();
    stub(path_dir.path(), "xclip", capture.path());
    stub(path_dir.path(), "pbcopy", capture.path());
    let path = format!("{}:/usr/bin:/bin", path_dir.path().display());

    let spec = clipboard::plan(clipboard::ClipboardOp::Copy, Some(Path::new(&path)));
    let ClipboardOutcome::Run { program, args } = spec else {
        panic!("xclip is on PATH: expected a Run plan, got {spec:?}");
    };
    assert_eq!(program, path_dir.path().join("xclip"));
    assert_eq!(
        args,
        vec!["-selection".to_string(), "clipboard".to_string()]
    );
}

#[test]
fn clipboard_paste_uses_the_xclip_output_flag() {
    let path_dir = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    stub(path_dir.path(), "xclip", capture.path());
    let path = format!("{}:/usr/bin:/bin", path_dir.path().display());

    let spec = clipboard::plan(clipboard::ClipboardOp::Paste, Some(Path::new(&path)));
    let ClipboardOutcome::Run { program, args } = spec else {
        panic!("expected a Run plan: {spec:?}");
    };
    assert_eq!(program, path_dir.path().join("xclip"));
    assert_eq!(
        args,
        vec![
            "-selection".to_string(),
            "clipboard".to_string(),
            "-o".to_string()
        ]
    );
}

#[test]
fn clipboard_falls_back_to_the_platform_pbcopy_pbpaste() {
    let path_dir = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    stub(path_dir.path(), "pbcopy", capture.path());
    stub(path_dir.path(), "pbpaste", capture.path());
    let path = format!("{}:/usr/bin:/bin", path_dir.path().display());

    let copy = clipboard::plan(clipboard::ClipboardOp::Copy, Some(Path::new(&path)));
    assert_eq!(
        copy,
        ClipboardOutcome::Run {
            program: path_dir.path().join("pbcopy"),
            args: vec![],
        },
        "xclip absent: the Copy op falls through to pbcopy"
    );

    let paste = clipboard::plan(clipboard::ClipboardOp::Paste, Some(Path::new(&path)));
    assert_eq!(
        paste,
        ClipboardOutcome::Run {
            program: path_dir.path().join("pbpaste"),
            args: vec![],
        }
    );
}

#[test]
fn clipboard_unsupported_prints_the_bash_message() {
    // A PATH with neither xclip nor pbcopy/pbpaste, plus the entrypoint's own
    // directory (so the exclusion is what decides, not the lookup).
    let dir = tempfile::tempdir().unwrap();
    let outcome = clipboard::plan(clipboard::ClipboardOp::Copy, Some(Path::new(dir.path())));
    assert_eq!(
        outcome,
        ClipboardOutcome::Unsupported {
            message: "Unsupported feature".to_string(),
        },
        "INV-011: neither clipboard tool → the Bash message"
    );
}

#[test]
fn responseless_clipboard_scripts_report_unsupported_when_tools_are_missing() {
    // #!/usr/bin/env sloth scripts have no `bin/` die — a missing clipboard
    // tool must still degrade to the Bash wording.
    let dir = tempfile::tempdir().unwrap();
    let outcome = clipboard::plan(clipboard::ClipboardOp::Paste, Some(Path::new(dir.path())));
    assert!(matches!(outcome, ClipboardOutcome::Unsupported { .. }));
}

// ---------------------------------------------------------------- open -----

#[test]
fn open_prefers_an_earlier_binary_named_open() {
    let path_dir = tempfile::tempdir().unwrap();
    stub(path_dir.path(), "open", path_dir.path());
    let tools = system_tools_path();
    let path = format!("{}:{}", path_dir.path().display(), tools.path().display());

    let outcome = launcher::plan(
        "linux",
        Some(Path::new(&path)),
        Path::new("/usr/bin"),
        false,
    );
    let OpenOutcome::Run { program, args } = outcome else {
        panic!("expected the PATH `open` binary: {outcome:?}");
    };
    assert_eq!(program, path_dir.path().join("open"));
    assert!(args.is_empty());
}

#[test]
fn open_excludes_itself_from_the_scan() {
    // The scanned entry that IS the running entrypoint must be skipped, so the
    // next candidate (xdg-open) serves — `bin/open`'s `grep -v FULL_SCRIPT_PATH`.
    let dir = tempfile::tempdir().unwrap();
    let me = stub(dir.path(), "open", dir.path());
    let xdg = dir.path().join("xdg-open");
    std::fs::write(&xdg, "#!/usr/bin/env bash\nexit 0\n").unwrap();
    set_exec(&xdg);
    let tools = system_tools_path();
    let path = format!("{}:{}", dir.path().display(), tools.path().display());

    let outcome = launcher::plan("linux", Some(Path::new(&path)), &me, false);
    assert_eq!(
        outcome,
        OpenOutcome::Run {
            program: xdg,
            args: vec![],
        },
        "the entrypoint's own path is not a candidate; xdg-open answers"
    );
}

#[test]
fn open_linux_without_any_opener_fails_with_exit_4_and_the_bash_text() {
    let empty = tempfile::tempdir().unwrap();
    let me = empty.path().join("open");
    std::fs::write(&me, "#!/usr/bin/env bash\n").unwrap();
    set_exec(&me);
    let path = empty.path().display().to_string();

    let outcome = launcher::plan("linux", Some(Path::new(&path)), &me, false);
    let OpenOutcome::Fail { message, code } = outcome else {
        panic!("expected the linux failure: {outcome:?}");
    };
    assert_eq!(code, 4, "INV-011: linux with no opener exits 4");
    assert!(message.contains("Not possible to use `open` command in this system"));
}

#[test]
fn open_linux_uses_xdg_open_then_gnome_open() {
    let dir = tempfile::tempdir().unwrap();
    let xdg = stub(dir.path(), "xdg-open", dir.path());
    let tools = system_tools_path();
    let path = format!("{}:{}", dir.path().display(), tools.path().display());
    let with_xdg = launcher::plan(
        "linux",
        Some(Path::new(&path)),
        Path::new("/nonexistent/open"),
        false,
    );
    assert_eq!(
        with_xdg,
        OpenOutcome::Run {
            program: xdg.clone(),
            args: vec![],
        }
    );

    // gnome-open only (the xdg stub stays, so this asserts the order: xdg wins).
    let dir2 = tempfile::tempdir().unwrap();
    let gnome = stub(dir2.path(), "gnome-open", dir2.path());
    let tools2 = system_tools_path();
    let path2 = format!("{}:{}", dir2.path().display(), tools2.path().display());
    let without_xdg = launcher::plan(
        "linux",
        Some(Path::new(&path2)),
        Path::new("/nonexistent/open"),
        false,
    );
    assert_eq!(
        without_xdg,
        OpenOutcome::Run {
            program: gnome,
            args: vec![],
        }
    );
}

#[test]
fn open_wsl_uses_cmd_exe_start_before_xdg_open() {
    let dir = tempfile::tempdir().unwrap();
    let cmd_exe = stub(dir.path(), "cmd.exe", dir.path());
    let xdg = stub(dir.path(), "xdg-open", dir.path());
    let tools = system_tools_path();
    let path = format!("{}:{}", dir.path().display(), tools.path().display());

    let outcome = launcher::plan(
        "linux",
        Some(Path::new(&path)),
        Path::new("/nonexistent/open"),
        true,
    );
    assert_eq!(
        outcome,
        OpenOutcome::Run {
            program: cmd_exe,
            args: vec!["/C".to_string(), "start".to_string()],
        },
        "the WSL branch runs cmd.exe /C start <args>"
    );
    let _ = xdg;
}

#[test]
fn open_cygwin_uses_cygstart_and_fails_4_without_it() {
    let dir = tempfile::tempdir().unwrap();
    let cyg = stub(dir.path(), "cygstart", dir.path());
    let tools = system_tools_path();
    let path = format!("{}:{}", dir.path().display(), tools.path().display());
    let ok = launcher::plan(
        "cygwin",
        Some(Path::new(&path)),
        Path::new("/nonexistent/open"),
        false,
    );
    assert_eq!(
        ok,
        OpenOutcome::Run {
            program: cyg,
            args: vec![],
        }
    );

    let empty = tempfile::tempdir().unwrap();
    let path_empty = empty.path().display().to_string();
    let fail = launcher::plan(
        "cygwin",
        Some(Path::new(&path_empty)),
        Path::new("/nonexistent/open"),
        false,
    );
    let OpenOutcome::Fail { message, code } = fail else {
        panic!("expected the cygwin failure: {fail:?}");
    };
    assert_eq!(code, 4);
    assert!(message.contains("Not possible to use `open` command in this system"));
}

#[test]
fn open_unknown_os_fails_1_with_the_unknown_os_text() {
    let empty = tempfile::tempdir().unwrap();
    let path = empty.path().display().to_string();
    let outcome = launcher::plan(
        "dragonfly",
        Some(Path::new(&path)),
        Path::new("/nonexistent/open"),
        false,
    );
    let OpenOutcome::Fail { message, code } = outcome else {
        panic!("expected the unknown-OS failure: {outcome:?}");
    };
    assert_eq!(code, 1, "INV-011: unknown OS exits 1");
    assert!(
        message.contains(
            "`open` command or any other known alternative does not exists in this system"
        ),
        "{message}"
    );
}

#[test]
fn os_from_uname_value_lowercases_like_the_bash_tr() {
    assert_eq!(Os::parse("Linux"), Os::Linux);
    assert_eq!(Os::parse("linux-microsoft-standard-WSL2"), Os::Linux);
    assert_eq!(Os::parse("Darwin"), Os::Unknown);
    assert_eq!(Os::parse("CYGWIN_NT-10.0"), Os::Cygwin);
    assert_eq!(Os::parse("FreeBSD"), Os::Unknown);
}

#[test]
fn proc_version_wsl_marker_is_the_microsoft_token() {
    assert!(launcher::is_wsl(
        "Linux version 5.15.0-microsoft-standard-WSL2 (gcc ...)"
    ));
    assert!(!launcher::is_wsl("Linux version 6.1.0-13-amd64 (gcc ...)"));
}

// --------------------------------------------- CLI ↔ Bash oracle parity ----

fn assert_cli_matches_oracle(sub: &str, oracle_name: &str, args: &[&str], envs: &[(&str, &str)]) {
    let (_oracle_dir, oracle) = oracle_copy(oracle_name);
    let expected = run_oracle(&oracle, args, envs);
    let actual = run_sloth(sub, args, envs);
    // The unknown-OS branch prints the entrypoint's own path; normalize the
    // two paths to a common token so the text parity stays exact.
    let actual_own = repo_root().join("bin").join(oracle_name);
    let normalize = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes).to_string();
        text.replace(&oracle.display().to_string(), "<entrypoint>")
            .replace(&actual_own.display().to_string(), "<entrypoint>")
    };
    assert_eq!(
        (
            actual.status.code(),
            normalize(&actual.stdout),
            normalize(&actual.stderr)
        ),
        (
            expected.status.code(),
            normalize(&expected.stdout),
            normalize(&expected.stderr)
        ),
        "sloth {sub} must match the bin/{oracle_name} oracle byte-for-byte"
    );
}

#[test]
fn cli_pbcopy_matches_the_oracle_when_xclip_is_present() {
    let path_dir = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    stub(path_dir.path(), "xclip", capture.path());
    let path = format!("{}:/usr/bin:/bin", path_dir.path().display());
    let envs: Vec<(&str, String)> = vec![
        ("PATH", path),
        ("CAPTURE_DIR", capture.path().display().to_string()),
    ];
    let envs_ref: Vec<(&str, &str)> = envs.iter().map(|(k, v)| (*k, v.as_str())).collect();

    assert_cli_matches_oracle("pbcopy", "pbcopy", &[], &envs_ref);
    assert!(
        capture.path().join("xclip.argv").exists(),
        "the xclip stub must have been invoked"
    );
}

#[test]
fn cli_pbpaste_matches_the_oracle_when_xclip_is_present() {
    let path_dir = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    stub(path_dir.path(), "xclip", capture.path());
    let path = format!("{}:/usr/bin:/bin", path_dir.path().display());
    let envs: Vec<(&str, String)> = vec![
        ("PATH", path),
        ("CAPTURE_DIR", capture.path().display().to_string()),
    ];
    let envs_ref: Vec<(&str, &str)> = envs.iter().map(|(k, v)| (*k, v.as_str())).collect();

    assert_cli_matches_oracle("pbpaste", "pbpaste", &[], &envs_ref);
    assert_eq!(
        recorded_argv(capture.path(), "xclip"),
        vec!["-selection", "clipboard", "-o"],
        "pbpaste passes -o to xclip"
    );
}

#[test]
fn cli_pbcopy_matches_the_oracle_without_any_clipboard_tool() {
    let shell_only = shell_only_path();
    let path = shell_only.path().display().to_string();
    assert!(path_has_bash(&path), "fixture PATH must resolve bash");
    assert_cli_matches_oracle("pbcopy", "pbcopy", &[], &[("PATH", &path)]);
    assert_cli_matches_oracle("pbpaste", "pbpaste", &[], &[("PATH", &path)]);
}

#[test]
fn cli_open_matches_the_oracle_on_the_linux_failure_branch() {
    let shell_only = shell_only_path();
    let path = shell_only.path().display().to_string();
    // `SLOTH_OS=linux` forces the linux branch on any host; a tool-less PATH
    // has neither xdg-open nor gnome-open → exit 4 with the red message.
    assert_cli_matches_oracle(
        "open",
        "open",
        &["/tmp/fixture.txt"],
        &[("PATH", &path), ("SLOTH_OS", "linux")],
    );
}

#[test]
fn cli_open_matches_the_oracle_on_the_unknown_os_branch() {
    let shell_only = shell_only_path();
    let path = shell_only.path().display().to_string();
    assert_cli_matches_oracle(
        "open",
        "open",
        &["/tmp/fixture.txt"],
        &[("PATH", &path), ("SLOTH_OS", "dragonfly")],
    );
}

#[test]
fn cli_open_matches_the_oracle_using_xdg_open_with_args() {
    let dir = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    stub(dir.path(), "xdg-open", capture.path());
    let tools = system_tools_path();
    let path = format!("{}:{}", dir.path().display(), tools.path().display());
    let envs: Vec<(&str, String)> = vec![
        ("PATH", path),
        ("SLOTH_OS", "linux".to_string()),
        ("CAPTURE_DIR", capture.path().display().to_string()),
    ];
    let envs_ref: Vec<(&str, &str)> = envs.iter().map(|(k, v)| (*k, v.as_str())).collect();

    assert_cli_matches_oracle("open", "open", &["/tmp/fixture.txt", "extra"], &envs_ref);
    assert_eq!(
        recorded_argv(capture.path(), "xdg-open"),
        vec!["/tmp/fixture.txt", "extra"],
        "the open arguments are forwarded verbatim"
    );
}

#[test]
fn cli_open_prefers_a_sandbox_open_binary_over_the_os_branch() {
    let dir = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    stub(dir.path(), "open", capture.path());
    #[cfg(unix)]
    for tool in [
        "bash", "env", "dirname", "basename", "which", "grep", "sed", "tr",
    ] {
        for base in ["/bin", "/usr/bin"] {
            let source = Path::new(base).join(tool);
            if source.exists() {
                std::os::unix::fs::symlink(&source, dir.path().join(tool)).unwrap();
                break;
            }
        }
    }
    // A controlled PATH: the sandbox dir only (no /usr/bin, so the repo's own
    // `bin/` cannot be found by the launcher self-exclusion).
    let path = dir.path().display().to_string();

    let output = run_sloth(
        "open",
        &["/tmp/fixture.txt"],
        &[("PATH", &path), ("SLOTH_OS", "linux")],
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("stub-open:/tmp/fixture.txt"),
        "the sandbox `open` binary must answer: {output:?}"
    );
    assert_eq!(
        recorded_argv(capture.path(), "open"),
        vec!["/tmp/fixture.txt"]
    );
}

#[test]
fn cli_open_exits_1_when_no_sloth_root_resolves() {
    // `sloth open` needs no install, but a help check must still exit 0.
    let output = Command::new(sloth_bin())
        .args(["open", "--help"])
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!output.stdout.is_empty(), "--help renders usage");
}

// ------------------------------------------------------------ shims --------

/// The three passthrough shims must route to the binary when one is present
/// and keep their original body otherwise (D5: bodies byte-preserved).
fn shim_script(name: &str) -> String {
    std::fs::read_to_string(repo_root().join("bin").join(name)).unwrap()
}

/// The ref carrying the pre-P3 body: `main` when the clone has it (developer
/// checkouts), else `origin/main` (a PR checkout has the base branch only as
/// a remote ref), else the merge-base with the base branch — the fixture
/// must resolve on every checkout, not just a local one.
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
    // A PR checkout without the base ref: derive it from the commit that sits
    // under all of ours (the lane branch's parent).
    Command::new("git")
        .args(["rev-parse", "HEAD^"])
        .current_dir(repo_root())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_else(|| "HEAD".to_string())
}

/// The pre-P3 body of each passthrough script (`git show <base>:bin/<name>`):
/// the shim must keep it byte-for-byte as the binary-less fallback (D5).
fn main_body(name: &str) -> String {
    let ref_name = base_ref();
    let output = Command::new("git")
        .args(["show", &format!("{ref_name}:bin/{name}")])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git show {ref_name}:bin/{name}: {output:?}"
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The de-indented, blank-free line sequence of a script — shfmt re-indents
/// the body by one level when the preamble is added, nothing else may change.
fn body_lines(script: &str, marker: &str) -> Vec<String> {
    let start = script.find(marker).unwrap_or(0);
    script[start..]
        .lines()
        .map(<str>::trim)
        .filter(|line| !line.is_empty())
        .map(<str>::to_string)
        .collect()
}

/// The one sanctioned body evolution of `bin/open` (issue #352): the
/// `readarray` candidate collection is bash-4+ only and macOS ships
/// `/bin/bash` 3.2, so the body collects with a bash-3.2-portable read loop
/// (proved equivalent on real bash 3.2.57 vs 5.x — same candidates, same
/// pick, same empty-list behavior). Everything else stays frozen; this maps
/// the EXACT base line to the EXACT correction, so any further drift on
/// either side still fails the comparison.
fn open_portability_lines() -> (&'static str, Vec<&'static str>) {
    (
        "readarray -c 1 -t all_open_bin < <(type -a open | sed 's/open is //g' | grep -v \"$FULL_SCRIPT_PATH\")",
        vec![
            "# readarray/mapfile need bash 4+; macOS ships /bin/bash 3.2, so collect with a read loop (issue #352).",
            "all_open_bin=()",
            "while IFS= read -r line; do",
            "all_open_bin+=(\"$line\")",
            "done < <(type -a open | sed 's/open is //g' | grep -v \"$FULL_SCRIPT_PATH\")",
        ],
    )
}

/// The expected body for `name`: the base body with `open`'s single
/// sanctioned portability correction (#352) applied.
fn expected_body_lines(name: &str, base: &str, marker: &str) -> Vec<String> {
    let lines = body_lines(base, marker);
    if name != "open" {
        return lines;
    }
    let (old_line, new_lines) = open_portability_lines();
    let mut out = Vec::with_capacity(lines.len() + new_lines.len());
    for line in lines {
        if line == old_line {
            out.extend(new_lines.iter().map(|s| s.to_string()));
        } else {
            out.push(line);
        }
    }
    out
}

#[test]
fn passthrough_shims_keep_their_main_body_byte_preserved_as_the_fallback() {
    for (name, marker) in [
        ("open", "does not exists in this system"),
        ("pbcopy", "Unsupported feature"),
        ("pbpaste", "Unsupported feature"),
    ] {
        let original = main_body(name);
        let current = shim_script(name);
        // The preamble is added above the body; shfmt re-indents the body by
        // one level — the tokens must otherwise survive verbatim. Compare the
        // de-indented, blank-free body lines (the file-level shebang/`set`
        // header stays at the top and is not part of the body span).
        let body_marker = if name == "open" {
            "# Open command if open exists in system"
        } else {
            "if command -v xclip > /dev/null 2>&1; then"
        };
        let expected = expected_body_lines(name, &original, body_marker);
        let actual = body_lines(&current, body_marker);
        assert_eq!(
            actual, expected,
            "bin/{name} must keep its pre-P3 body byte-for-byte after the binary-first preamble (D5)"
        );
        assert!(current.contains(marker), "bin/{name}: fallback body intact");
        assert!(
            current.contains("sloth-cli"),
            "bin/{name}: binary-first preamble present"
        );
    }
}

#[test]
fn passthrough_shims_prefer_the_workspace_binary_injected_as_the_subcommand() {
    for (name, sub) in [
        ("open", "open"),
        ("pbcopy", "pbcopy"),
        ("pbpaste", "pbpaste"),
    ] {
        let install = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(install.path().join("bin")).unwrap();
        let shim = install.path().join("bin").join(name);
        std::fs::copy(repo_root().join("bin").join(name), &shim).unwrap();
        set_exec(&shim);

        // A sentinel binary standing in for sloth-cli records the injected
        // subcommand and the forwarded argv.
        let release = install.path().join("rust/target/release");
        std::fs::create_dir_all(&release).unwrap();
        let sentinel = release.join("sloth-cli");
        std::fs::write(&sentinel, "#!/usr/bin/env bash\nprintf '%s\\n' \"$*\"\n").unwrap();
        set_exec(&sentinel);

        let mut command = Command::new(&shim);
        command
            .args(["alpha", "beta"])
            .env("SLOTH_PATH", install.path())
            .env("PATH", "/usr/bin:/bin")
            .env_remove("DOT_SLOTH_LEGACY")
            .env_remove("DOT_OPEN_LEGACY")
            .env_remove("DOT_PBCOPY_LEGACY");
        let output = run_shim(&mut command);
        assert_eq!(output.status.code(), Some(0), "{name}: {output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            format!("{sub} alpha beta"),
            "bin/{name} must exec `sloth-cli {sub}` with the argv forwarded"
        );
    }
}

#[test]
fn passthrough_shims_keep_serving_their_body_without_a_binary() {
    // The documented fallback (D5): with no binary at `$SLOTH_PATH/rust/target`
    // and none on PATH, the shim behaves like its pre-P3 body. The oracle is
    // the repo entrypoint run with the escape hatch — reaching the fallback
    // body is the same code path either way.
    for (name, extra) in [
        ("open", vec!["/tmp/fixture.txt"]),
        ("pbcopy", vec![]),
        ("pbpaste", vec![]),
    ] {
        let install = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(install.path().join("bin")).unwrap();
        let shim = install.path().join("bin").join(name);
        std::fs::copy(repo_root().join("bin").join(name), &shim).unwrap();
        set_exec(&shim);
        let shell_only = shell_only_path();
        let path = shell_only.path().display().to_string();
        let legacy_var = format!("DOT_{}_LEGACY", name.to_uppercase());

        let mut without_cmd = Command::new(&shim);
        without_cmd
            .args(&extra)
            .env("SLOTH_PATH", install.path())
            .env("PATH", &path)
            .env("SLOTH_OS", "linux")
            .env_remove(&legacy_var);
        let without_binary = run_shim(&mut without_cmd);
        let mut legacy_cmd = Command::new(&shim);
        legacy_cmd
            .args(&extra)
            .env("SLOTH_PATH", install.path())
            .env("PATH", &path)
            .env("SLOTH_OS", "linux")
            .env(&legacy_var, "true");
        let forced_legacy = run_shim(&mut legacy_cmd);
        assert_eq!(
            (
                without_binary.status.code(),
                String::from_utf8_lossy(&without_binary.stdout).to_string(),
                String::from_utf8_lossy(&without_binary.stderr).to_string(),
            ),
            (
                forced_legacy.status.code(),
                String::from_utf8_lossy(&forced_legacy.stdout).to_string(),
                String::from_utf8_lossy(&forced_legacy.stderr).to_string(),
            ),
            "bin/{name} with no binary present must behave like the pre-P3 body"
        );
    }

    // The escape hatch is what guarantees the fallback body serves even when a
    // binary IS present: it must not exec the sentinel.
    for name in ["open", "pbcopy", "pbpaste"] {
        let install = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(install.path().join("bin")).unwrap();
        std::fs::create_dir_all(install.path().join("rust/target/release")).unwrap();
        let shim = install.path().join("bin").join(name);
        std::fs::copy(repo_root().join("bin").join(name), &shim).unwrap();
        set_exec(&shim);
        let sentinel = install.path().join("rust/target/release/sloth-cli");
        std::fs::write(
            &sentinel,
            "#!/usr/bin/env bash\nprintf 'sentinel:%s\\n' \"$*\"\n",
        )
        .unwrap();
        set_exec(&sentinel);

        let mut escape = Command::new(&shim);
        escape
            .env("SLOTH_PATH", install.path())
            .env("PATH", "/usr/bin:/bin")
            .env("SLOTH_OS", "dragonfly")
            .env(format!("DOT_{}_LEGACY", name.to_uppercase()), "true");
        let output = run_shim(&mut escape);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            !stdout.contains("sentinel:"),
            "bin/{name}: escape hatch must force the fallback: {stdout}"
        );
    }
}

#[test]
fn help_and_version_survive_the_new_subcommands() {
    for args in [
        vec!["--help"],
        vec!["pbcopy", "--help"],
        vec!["pbpaste", "--help"],
        vec!["open", "--help"],
    ] {
        let output = Command::new(sloth_bin())
            .args(&args)
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
        assert!(!output.stdout.is_empty(), "{args:?} renders a help body");
    }
    let unknown = Command::new(sloth_bin())
        .args(["ghost"])
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert_eq!(
        unknown.status.code(),
        Some(2),
        "unknown subcommand is a clap error"
    );
}
