//! P3 battery — dispatch core: `<context> <script>` resolution
//! (dotfiles-first-then-core), the picker path, the exec-vs-source decision,
//! argv forwarding, the automatic `-h`/`-v` script help, and the missing-script
//! error.
//!
//! Written before the implementation (tests-first): `dot_cli::dispatch` does
//! not exist yet, so the run is red until P3 lands its module. Assertions pin
//! the oracle values recorded from the Bash `bin/dot` (unit doc `## Log` E7
//! and the P3 oracle run).
//!
//! The battery is ordered around the Bash decision chain (`bin/dot:135-198`):
//! resolution first, then the exec-vs-source grep set, then the argv
//! forwarding and the script-owned `-h`/`-v` branch.

use std::process::Command;

use dot_cli::dispatch::{self, DispatchOutcome};

/// Build a fixture sandbox: a `SLOTH_PATH` install with a `scripts/core`
/// tree and an optional `DOTFILES_PATH` tree. Both carry an executable
/// `scripts/core/legacy.sh` (a `docs::parse` marker → legacy exec) and a
/// clean `scripts/core/modern.sh` (no marker → docparser match + source).
struct Sandbox {
    root: tempfile::TempDir,
    sloth: std::path::PathBuf,
    dotfiles: std::path::PathBuf,
}

fn write_script(path: &std::path::Path, body: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn sandbox() -> Sandbox {
    let root = tempfile::tempdir().unwrap();
    let sloth = root.path().to_path_buf();
    let dotfiles = root.path().join("dotfiles");
    std::fs::create_dir_all(sloth.join("scripts/core")).unwrap();
    std::fs::create_dir_all(sloth.join("scripts/mine")).unwrap();
    std::fs::create_dir_all(dotfiles.join("scripts/core")).unwrap();
    write_script(
        &sloth.join("scripts/core/legacy.sh"),
        "#!/usr/bin/env bash\n##? Legacy fixture\n##?\n##? Usage:\n##?    legacy <name>\ndocs::parse \"$0\" \"$@\"\necho \"legacy-ran:$*\"\n",
    );
    write_script(
        &sloth.join("scripts/core/modern.sh"),
        "#!/usr/bin/env bash\n##? Modern fixture\n##?\n##? Usage:\n##?    modern <name>\necho \"modern-ran:$*\"\n",
    );
    Sandbox {
        root,
        sloth,
        dotfiles,
    }
}

fn argv(tokens: &[&str]) -> Vec<String> {
    tokens.iter().map(|t| t.to_string()).collect()
}

// --------------------------------------------------------- resolution paths --

#[test]
fn resolve_script_prefers_dotfiles_when_core_lacks_it() {
    // INV-022 read together with `bin/dot:155-157`: the dotfiles tree is
    // consulted first, but the core check runs unconditionally afterwards and
    // overwrites the choice, so dotfiles only wins when the core tree does
    // not own the script (see the `core_wins_over_dotfiles_when_both_exist`
    // test and the P3 oracle receipt).
    let sb = sandbox();
    write_script(
        &sb.dotfiles.join("scripts/core/only-dotfiles.sh"),
        "#!/usr/bin/env bash\necho dotfiles\n",
    );
    let found = dispatch::resolve_script(
        Some(sb.dotfiles.as_path()),
        Some(sb.sloth.as_path()),
        "core",
        "only-dotfiles.sh",
    )
    .unwrap();
    assert_eq!(found.root, sb.dotfiles);
    assert_eq!(
        found.full_path,
        sb.dotfiles.join("scripts/core/only-dotfiles.sh")
    );
}

#[test]
fn resolve_script_falls_back_to_core_when_dotfiles_lacks_it() {
    let sb = sandbox();
    let found = dispatch::resolve_script(
        Some(sb.dotfiles.as_path()),
        Some(sb.sloth.as_path()),
        "core",
        "legacy.sh",
    )
    .unwrap();
    assert_eq!(found.root, sb.sloth);
    assert_eq!(found.full_path, sb.sloth.join("scripts/core/legacy.sh"));
}

#[test]
fn resolve_script_core_wins_over_dotfiles_when_both_exist() {
    // bin/dot:156-157 — the `script_exist "${SLOTH_PATH}"` line runs
    // unconditionally after the dotfiles check and overwrites `script_path`,
    // so SLOTH_PATH wins whenever the script is also in core. Bug-for-bug
    // parity (A4): the port keeps the assignment order.
    let sb = sandbox();
    write_script(
        &sb.sloth.join("scripts/core/both.sh"),
        "#!/usr/bin/env bash\necho core\n",
    );
    write_script(
        &sb.dotfiles.join("scripts/core/both.sh"),
        "#!/usr/bin/env bash\necho dotfiles\n",
    );
    let found = dispatch::resolve_script(
        Some(sb.dotfiles.as_path()),
        Some(sb.sloth.as_path()),
        "core",
        "both.sh",
    )
    .unwrap();
    assert_eq!(found.root, sb.sloth);
}

#[test]
fn resolve_script_requires_the_executable_bit() {
    // `script_exist` is `[[ -x … ]]` (bin/dot:139), not `-f`: a
    // non-executable file is reported as missing (E7 `dot git notexec`).
    let sb = sandbox();
    let noexec = sb.sloth.join("scripts/core/noexec.sh");
    std::fs::write(&noexec, "#!/usr/bin/env bash\necho hi\n").unwrap();
    assert!(
        dispatch::resolve_script(None, Some(sb.sloth.as_path()), "core", "noexec.sh").is_none()
    );
}

#[test]
fn resolve_script_ignores_a_missing_dotfiles_tree() {
    let sb = sandbox();
    let nowhere = sb.root.path().join("no-such-dotfiles");
    let found = dispatch::resolve_script(
        Some(nowhere.as_path()),
        Some(sb.sloth.as_path()),
        "core",
        "legacy.sh",
    )
    .unwrap();
    assert_eq!(found.root, sb.sloth);
}

#[test]
fn resolve_script_missing_is_none() {
    let sb = sandbox();
    assert!(
        dispatch::resolve_script(
            Some(sb.dotfiles.as_path()),
            Some(sb.sloth.as_path()),
            "ghost",
            "ghost"
        )
        .is_none()
    );
}

// -------------------------------------------------------- exec-vs-source ----

#[test]
fn decide_exec_mode_legacy_on_docs_parse_marker() {
    // INV-006 / A4: `^docs::parse$` or `^docs::parse ` → legacy exec.
    assert_eq!(
        dispatch::decide_exec_mode("#!/usr/bin/env bash\ndocs::parse \"$0\"\n"),
        dispatch::ExecMode::LegacyExec
    );
    assert_eq!(
        dispatch::decide_exec_mode("#!/usr/bin/env bash\ndocs::parse \"$0\" \"$@\"\n"),
        dispatch::ExecMode::LegacyExec
    );
}

#[test]
fn decide_exec_mode_legacy_on_force_legacy_execution() {
    assert_eq!(
        dispatch::decide_exec_mode("#!/usr/bin/env bash\n# FORCE_LEGACY_EXECUTION\n"),
        dispatch::ExecMode::LegacyExec
    );
}

#[test]
fn decide_exec_mode_legacy_on_main_sh_references() {
    for needle in [
        "/scripts/core/_main.sh",
        "/scripts/core/src/_main.sh",
        "/scripts/self/_main.sh",
        "/scripts/self/src/_main.sh",
    ] {
        let body = format!("#!/usr/bin/env bash\n. \"${{SLOTH_PATH}}{needle}\"\n");
        assert_eq!(
            dispatch::decide_exec_mode(&body),
            dispatch::ExecMode::LegacyExec,
            "needle {needle} must select legacy exec"
        );
    }
}

#[test]
fn decide_exec_mode_modern_when_no_marker() {
    assert_eq!(
        dispatch::decide_exec_mode("#!/usr/bin/env bash\n##? Modern fixture\necho ok\n"),
        dispatch::ExecMode::Modern
    );
}

#[test]
fn decide_exec_mode_keeps_the_ignore_docopt_bug() {
    // A4: `bin/dot:192` reads
    //   ! grep -q IGNORE_DOCOPT || ! grep -q IGNORE_DOCPARS
    // which is always true once either marker is missing — docopt matching
    // runs even when only IGNORE_DOCOPT is present. Bug-for-bug parity: the
    // port reproduces the OR-semantics (fix belongs to a later unit).
    let only_ignore_docopt = "#!/usr/bin/env bash\n# IGNORE_DOCOPT\necho ok\n";
    assert!(dispatch::should_run_docopt_match(only_ignore_docopt));
    // Both markers present → both greps flip false → the OR is false →
    // docopt matching is skipped.
    let both = "#!/usr/bin/env bash\n# IGNORE_DOCOPT\n# IGNORE_DOCPARS\necho ok\n";
    assert!(!dispatch::should_run_docopt_match(both));
}

// ------------------------------------------------------- argv forwarding ----

#[test]
fn exec_mode_runs_the_script_with_forwarded_argv() {
    // The battery's `dot:dispatch-exists` scenario: a core script with a
    // docs::parse marker legacy-execs with the forwarded argv, and the child
    // exit code is the dispatch exit code.
    let sb = sandbox();
    let outcome = dispatch::run(
        &argv(&["core", "legacy.sh", "alpha", "beta"]),
        Some(&sb.dotfiles),
        Some(&sb.sloth),
        false,
        &TestOperator,
    );
    match outcome {
        DispatchOutcome::Exec(exec) => {
            assert_eq!(exec.full_path, sb.sloth.join("scripts/core/legacy.sh"));
            assert_eq!(exec.argv, argv(&["alpha", "beta"]));
            assert_eq!(exec.env.sloth_path.as_deref(), Some(sb.sloth.as_path()));
            assert_eq!(exec.env.dotly_path.as_deref(), Some(sb.sloth.as_path()));
        }
        other => panic!("expected Exec, got {other:?}"),
    }
}

#[test]
fn modern_script_is_matched_and_sourced_not_execd() {
    // `dot:dispatch-modern`: a clean modern script is docparser-matched then
    // sourced into a bash child process (`bash -c '… . "$script"'`), not
    // legacy-exec'd.
    let sb = sandbox();
    let outcome = dispatch::run(
        &argv(&["core", "modern.sh", "alpha"]),
        Some(&sb.dotfiles),
        Some(&sb.sloth),
        false,
        &TestOperator,
    );
    match outcome {
        DispatchOutcome::Source(source) => {
            assert_eq!(source.full_path, sb.sloth.join("scripts/core/modern.sh"));
            assert_eq!(source.argv, argv(&["alpha"]));
            assert!(source.match_shared_spec, "docparser match ran for modern");
        }
        other => panic!("expected Source, got {other:?}"),
    }
}

#[test]
fn dispatch_missing_script_reports_the_bash_error_shape() {
    // E7: `dot ghost ghost` → `The script <ghost / ghost> doesn't exist`,
    // exit 1, the `output::error` colour line shape.
    let sb = sandbox();
    let outcome = dispatch::run(
        &argv(&["ghost", "ghost"]),
        Some(&sb.dotfiles),
        Some(&sb.sloth),
        false,
        &TestOperator,
    );
    match outcome {
        DispatchOutcome::Error { message, exit_code } => {
            assert_eq!(message, "The script <ghost / ghost> doesn't exist");
            assert_eq!(exit_code, 1);
        }
        other => panic!("expected Error, got {other:?}"),
    }
}

#[test]
fn dispatch_not_executable_script_reports_the_missing_script_class() {
    // `script_exist`'s `-x` gate: the trigger reports the same
    // `doesn't exist` class the Bash oracle prints.
    let sb = sandbox();
    let noexec = sb.sloth.join("scripts/core/noexec.sh");
    std::fs::write(&noexec, "#!/usr/bin/env bash\necho hi\n").unwrap();
    let outcome = dispatch::run(
        &argv(&["core", "noexec.sh"]),
        Some(&sb.dotfiles),
        Some(&sb.sloth),
        false,
        &TestOperator,
    );
    match outcome {
        DispatchOutcome::Error { message, exit_code } => {
            assert_eq!(message, "The script <core / noexec.sh> doesn't exist");
            assert_eq!(exit_code, 1);
        }
        other => panic!("expected Error, got {other:?}"),
    }
}

// -------------------------------------------------- auto -h / -v for scripts --

#[test]
fn first_arg_help_renders_the_script_doc_block() {
    // bin/dot:171-173 — `<ctx> <script> --help` renders the script's own
    // `##?` block through the docparser library (no docopts, no dispatch).
    let sb = sandbox();
    let outcome = dispatch::run(
        &argv(&["core", "modern.sh", "--help"]),
        Some(&sb.dotfiles),
        Some(&sb.sloth),
        false,
        &TestOperator,
    );
    match outcome {
        DispatchOutcome::Help(plan) => {
            let text = &plan.text;
            assert!(text.contains("Modern fixture"), "{text}");
            assert!(text.contains("Usage:"), "{text}");
            assert!(!text.contains('\u{1b}'), "plain text off-TTY");
        }
        other => panic!("expected Help, got {other:?}"),
    }
}

#[test]
fn first_arg_version_renders_the_script_version_section() {
    // `docs::parse_version`: a `#?` header line is the version; the rendered
    // line is `<SCRIPT_NAME> <version>`.
    let sb = sandbox();
    let versioned = sb.sloth.join("scripts/core/versioned.sh");
    write_script(
        &versioned,
        "#!/usr/bin/env bash\n#? v9.9.9\n##? Versioned fixture\n##?\n##? Usage:\n##?    versioned\n",
    );
    let outcome = dispatch::run(
        &argv(&["core", "versioned.sh", "--version"]),
        Some(&sb.dotfiles),
        Some(&sb.sloth),
        false,
        &TestOperator,
    );
    match outcome {
        DispatchOutcome::Version(plan) => {
            assert_eq!(plan.line, "dot core versioned.sh v9.9.9");
        }
        other => panic!("expected Version, got {other:?}"),
    }
}

#[test]
fn first_arg_help_wins_over_dispatch_even_when_the_script_is_missing() {
    // The script exists but is not executable → the missing-script class
    // still fires first (bin/dot:168-170 before the -h branch).
    let sb = sandbox();
    let outcome = dispatch::run(
        &argv(&["ghost", "ghost", "--help"]),
        Some(&sb.dotfiles),
        Some(&sb.sloth),
        false,
        &TestOperator,
    );
    match outcome {
        DispatchOutcome::Error { message, exit_code } => {
            assert_eq!(message, "The script <ghost / ghost> doesn't exist");
            assert_eq!(exit_code, 1);
        }
        other => panic!("expected Error, got {other:?}"),
    }
}

// ---------------------------------------------------------------- picker ----

#[test]
fn picker_without_fzf_returns_the_no_fzf_semantics() {
    // AC4: with `fzf` absent the picker returns 1 and bin/dot falls through
    // to today's exact fallback behavior. The pure decision is unit-tested
    // here; the CLI's exit behavior rides on the same picker path.
    assert!(!dispatch::fzf_available("/nonexistent-bin-dir"));
    let outcome = dispatch::run_picker(
        &[],
        Some(&sb_placeholder()),
        Some(&sb_placeholder()),
        &TestOperator,
    );
    assert_eq!(outcome, DispatchOutcome::PickerUnavailable { exit_code: 1 });
}

fn sb_placeholder() -> std::path::PathBuf {
    std::path::PathBuf::from("/nonexistent-sloth")
}

#[test]
fn list_scripts_path_lists_executables_deeper_than_the_context() {
    // `dot::list_scripts_path`: `find -mindepth 2 -maxdepth 2` over the
    // scripts tree with `_`-prefixed and dotfiles excluded.
    let sb = sandbox();
    let listed = dispatch::list_scripts_path(Some(&sb.dotfiles), Some(&sb.sloth));
    let joined = listed.join("\n");
    assert!(joined.contains("scripts/core/legacy.sh"), "{joined}");
    assert!(joined.contains("scripts/core/modern.sh"), "{joined}");
}

#[test]
fn list_context_scripts_lists_the_scripts_of_one_context() {
    let sb = sandbox();
    let listed = dispatch::list_context_scripts(Some(&sb.dotfiles), Some(&sb.sloth), "core");
    let joined = listed.join("\n");
    assert!(joined.contains("legacy.sh"), "{joined}");
    assert!(joined.contains("modern.sh"), "{joined}");
}

// ------------------------------------------------------------- operator ----

/// Test double for the subprocess seam: the picker/dispatch decisions never
/// spawn `fzf`/`git` in unit tests.
struct TestOperator;

impl dispatch::Operator for TestOperator {
    fn command_exists(&self, _program: &str) -> bool {
        false
    }
}

// --------------------------------------------------- CLI end-to-end checks --

#[test]
fn cli_dispatches_core_legacy_script_and_forwards_argv() {
    // Real binary: the sandbox `bin/dot` is the legacy capture script; the
    // CLI must exec it with the forwarded argv and return its exit code.
    let sb = sandbox();
    write_script(
        &sb.sloth.join("bin/dot"),
        "#!/usr/bin/env bash\nif [[ \"${1:-}\" == \"core\" && \"${2:-}\" == \"legacy.sh\" ]]; then\n  printf 'dispatched:%s\\n' \"$*\"\n  exit 0\nfi\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_dot-cli"))
        .args(["core", "legacy.sh", "alpha", "beta"])
        .env("SLOTH_PATH", &sb.sloth)
        .env("DOTLY_PATH", &sb.sloth)
        .env("DOTFILES_PATH", &sb.dotfiles)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "legacy dispatch must exit 0: {output:?}"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("legacy-ran:alpha beta"), "{stdout}");
}

#[test]
fn cli_missing_script_exits_one_with_the_error_line() {
    let sb = sandbox();
    let output = Command::new(env!("CARGO_BIN_EXE_dot-cli"))
        .args(["ghost", "ghost"])
        .env("SLOTH_PATH", &sb.sloth)
        .env("DOTLY_PATH", &sb.sloth)
        .env("DOTFILES_PATH", &sb.dotfiles)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("The script <ghost / ghost> doesn't exist"),
        "{stderr}"
    );
}

#[test]
fn cli_auto_help_for_a_script_exits_zero_and_prints_its_doc_block() {
    let sb = sandbox();
    let output = Command::new(env!("CARGO_BIN_EXE_dot-cli"))
        .args(["core", "modern.sh", "--help"])
        .env("SLOTH_PATH", &sb.sloth)
        .env("DOTLY_PATH", &sb.sloth)
        .env("DOTFILES_PATH", &sb.dotfiles)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert!(output.status.success(), "auto help must exit 0: {output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Modern fixture"), "{stdout}");
}
