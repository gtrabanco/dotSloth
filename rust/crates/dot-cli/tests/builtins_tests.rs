//! P2 battery — built-in parity (`-v`, `-l`, `--prefix`, `shellenv`,
//! self-update / async-update delegation) and `dot -h` rendered from the
//! `##?` block through the docparser library.
//!
//! Written before the implementation (tests-first): the module the tests
//! import does not exist yet, so the run is red until P2 lands its
//! `builtins` module. Assertions pin the oracle values recorded from the
//! Bash `bin/dot` (unit doc `## Log` E7 and the P2 oracle run).

use std::process::Command;

use assert_cmd::assert::OutputAssertExt;
use dot_cli::builtins::{self, Builtin, Operator};
use predicates::prelude::*;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_dot-cli"))
}

/// A temp dir holding an executable `bin/dot` stub that echoes its argv.
/// Delegated built-ins call `${SLOTH_PATH}/bin/dot`; the stub keeps the
/// delegation testable without docopts or a real update chain.
fn stub_install() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let bin_dir = dir.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    let stub = bin_dir.join("dot");
    std::fs::write(&stub, "#!/usr/bin/env bash\nprintf 'argv:%s\\n' \"$*\"\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    dir
}

fn git_sandbox() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(status.success(), "git init sandbox must succeed");
    dir
}

fn tag_sandbox(tag: &str) -> tempfile::TempDir {
    let dir = git_sandbox();
    let commit = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args([
            "-c",
            "user.name=dot-cli",
            "-c",
            "user.email=dot-cli@example.com",
            "commit",
            "--allow-empty",
            "-m",
            "seed",
        ])
        .status()
        .unwrap();
    assert!(commit.success(), "seed commit must succeed");
    let tag_status = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args(["tag", tag])
        .status()
        .unwrap();
    assert!(tag_status.success(), "tag must succeed");
    dir
}

// ---------------------------------------------------------------- version -v

#[test]
fn version_flag_prints_sloth_version_from_git_describe() {
    let sandbox = tag_sandbox("v1.2.3");
    bin()
        .args(["-v"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env_remove("HOMEBREW_SLOTH")
        .assert()
        .success()
        .stdout(predicate::str::contains(".Sloth v1.2.3"))
        .stderr(predicate::str::is_empty());
}

#[test]
fn version_without_tag_keeps_empty_parity() {
    // INV-018: no tags → `git describe` fails → `.Sloth ` (empty version),
    // exit 0 — the Bash behavior the port must preserve.
    let sandbox = git_sandbox();
    bin()
        .args(["--version"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env_remove("HOMEBREW_SLOTH")
        .assert()
        .success()
        .stdout(predicate::str::contains(".Sloth"));
}

#[test]
fn version_offline_is_still_a_version_answer() {
    // No git repository at all: `git describe` fails the same way and the
    // prefix stays on stdout with exit 0.
    let plain = tempfile::tempdir().unwrap();
    bin()
        .args(["-v"])
        .env("SLOTH_PATH", plain.path())
        .env("DOTLY_PATH", plain.path())
        .env_remove("HOMEBREW_SLOTH")
        .assert()
        .success()
        .stdout(predicate::str::contains(".Sloth"));
}

// ----------------------------------------------------------------- latest -l

#[test]
fn latest_offline_prints_empty_version_and_exits_zero() {
    // E7/INV-018: without a reachable remote `ls-remote` yields nothing and
    // Bash prints `.Sloth v` exit 0. The Rust built-in keeps the prefix and
    // the exit code.
    let sandbox = git_sandbox();
    bin()
        .args(["-l"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env("SLOTH_DEFAULT_URL", "file:///nonexistent-dotsloth-remote")
        .env_remove("HOMEBREW_SLOTH")
        .assert()
        .success()
        .stdout(predicate::str::contains(".Sloth v"));
}

// ------------------------------------------------------------------ prefix --

#[test]
fn prefix_prints_the_resolved_sloth_path() {
    let sandbox = tempfile::tempdir().unwrap();
    bin()
        .args(["--prefix"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env_remove("HOMEBREW_SLOTH")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            sandbox.path().to_string_lossy().as_ref(),
        ));
}

#[test]
fn prefix_requires_an_env_root() {
    // `--prefix` with no resolvable install is the preamble error, exit 1.
    let empty = tempfile::tempdir().unwrap();
    bin()
        .args(["--prefix"])
        .env_remove("SLOTH_PATH")
        .env_remove("DOTLY_PATH")
        .env("HOME", empty.path())
        .current_dir(empty.path())
        .assert()
        .code(1);
}

// -------------------------------------------------------------------- help --

#[test]
fn help_renders_the_bin_dot_doc_block_via_docparser() {
    // AC3: same text as `docs::parse_docopt` over `bin/dot`'s own `##?`
    // block — usage lines, Arguments and Options sections, backtick spans
    // plain-text when stdout is not a TTY. The sandbox install carries a copy
    // of the shipped `bin/dot` (the help block is read from the resolved
    // install's `bin/dot`).
    let sandbox = tempfile::tempdir().unwrap();
    let bin_dir = sandbox.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../../bin/dot"),
        bin_dir.join("dot"),
    )
    .unwrap();
    let output = bin()
        .args(["-h"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Execute lazy scripts in your dotfiles"));
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("dot <context> <script> [<args>...]"));
    assert!(stdout.contains("Arguments:"));
    assert!(stdout.contains("Options:"));
    assert!(stdout.contains("-h --help"));
    // Non-TTY stdout carries the plain-text fallback: no ANSI escapes.
    assert!(!stdout.contains('\u{1b}'));
}

#[test]
fn help_has_no_docopts_gate() {
    // AC3/D1: the Rust help path never shells out to docopts; the error text
    // of the Bash gate must not appear on any stream.
    let sandbox = tempfile::tempdir().unwrap();
    let bin_dir = sandbox.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../../bin/dot"),
        bin_dir.join("dot"),
    )
    .unwrap();
    let output = bin()
        .args(["--help"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let joined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!joined.contains("docopts"));
}

// ------------------------------------------------------- delegation builtins

#[test]
fn self_update_delegates_to_core_update() {
    let sandbox = stub_install();
    bin()
        .args(["self-update"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env("HOME", sandbox.path())
        .env("PATH", "/usr/bin:/bin")
        .assert()
        .success()
        .stdout(predicate::str::contains("argv:core update"));
}

#[test]
fn self_update_only_delegates_when_it_is_the_whole_argv() {
    // `bin/dot:64` gates the delegation on `args::total_is 1`; with a second
    // token the invocation falls through to dispatch instead.
    let sandbox = stub_install();
    bin()
        .args(["self-update", "extra"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env("HOME", sandbox.path())
        .env("PATH", "/usr/bin:/bin")
        .assert()
        .failure()
        .stderr(predicate::str::contains("doesn't exist"));
}

#[test]
fn async_update_delegates_to_core_update_async() {
    let sandbox = stub_install();
    bin()
        .args(["async-update"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env("HOME", sandbox.path())
        .env("PATH", "/usr/bin:/bin")
        .assert()
        .success()
        .stdout(predicate::str::contains("argv:core update --async"));
}

#[test]
fn shellenv_delegates_to_loader_shellenv() {
    let sandbox = stub_install();
    bin()
        .args(["shellenv"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env("HOME", sandbox.path())
        .env("PATH", "/usr/bin:/bin")
        .assert()
        .success()
        .stdout(predicate::str::contains("argv:core loader shellenv"));
}

#[test]
fn update_alias_delegates_like_self_update() {
    let sandbox = stub_install();
    bin()
        .args(["update"])
        .env("SLOTH_PATH", sandbox.path())
        .env("DOTLY_PATH", sandbox.path())
        .env("HOME", sandbox.path())
        .env("PATH", "/usr/bin:/bin")
        .assert()
        .success()
        .stdout(predicate::str::contains("argv:core update"));
}

// ------------------------------------------------------------------- unit --

/// The argv the CLI owns, wrapped for `classify` (which speaks `&[String]`).
fn argv_of(tokens: &[&str]) -> Vec<String> {
    tokens.iter().map(|t| t.to_string()).collect()
}

#[test]
fn classify_builtins_and_dispatch_shape() {
    let classify = |tokens: &[&str]| builtins::classify(&argv_of(tokens));
    assert_eq!(classify(&["-v"]), Builtin::Version);
    assert_eq!(classify(&["--version"]), Builtin::Version);
    assert_eq!(classify(&["-l"]), Builtin::Latest);
    assert_eq!(classify(&["--latest"]), Builtin::Latest);
    assert_eq!(classify(&["--prefix"]), Builtin::Prefix);
    assert_eq!(classify(&["shellenv"]), Builtin::Shellenv);
    assert_eq!(
        classify(&["self-update"]),
        Builtin::SelfUpdate { only: true }
    );
    assert_eq!(classify(&["update"]), Builtin::SelfUpdate { only: true });
    assert_eq!(
        classify(&["self-update", "extra"]),
        Builtin::SelfUpdate { only: false }
    );
    assert_eq!(classify(&["async-update"]), Builtin::AsyncUpdate);
    assert_eq!(classify(&["async-update", "extra"]), Builtin::Dispatch);
    assert_eq!(classify(&["-h"]), Builtin::Help);
    assert_eq!(classify(&["--help"]), Builtin::Help);
    assert_eq!(classify(&[]), Builtin::Picker);
    assert_eq!(classify(&["core"]), Builtin::Picker);
    assert_eq!(classify(&["core", "lint"]), Builtin::Dispatch);
}

#[test]
fn current_version_uses_git_describe() {
    struct Describe;
    impl Operator for Describe {
        fn run(&self, program: &str, args: &[&str], _git: &std::path::Path) -> Option<String> {
            assert_eq!(program, "git");
            // `git -C <sloth>` then the describe flags (sloth_update.sh:99).
            assert_eq!(args[0], "-C");
            assert_eq!(&args[2..], ["describe", "--tags", "--abbrev=0"]);
            Some("v9.9.9".to_string())
        }
    }
    assert_eq!(
        builtins::current_version(&Describe, std::path::Path::new("/tmp"), false),
        "v9.9.9"
    );
}

#[test]
fn current_version_is_empty_when_git_fails() {
    struct Failing;
    impl Operator for Failing {
        fn run(&self, _p: &str, _a: &[&str], _g: &std::path::Path) -> Option<String> {
            None
        }
    }
    assert_eq!(
        builtins::current_version(&Failing, std::path::Path::new("/tmp"), false),
        ""
    );
}

#[test]
fn latest_version_sorts_remote_tags_version_order() {
    struct LsRemote;
    impl Operator for LsRemote {
        fn run(&self, program: &str, args: &[&str], _git: &std::path::Path) -> Option<String> {
            assert_eq!(program, "git");
            // `git -C <sloth> ls-remote --tags --refs <url> v*.*.*`
            assert_eq!(args[0], "-C");
            assert_eq!(args[2], "ls-remote");
            Some(
                [
                    "abc\trefs/tags/v1.0.0",
                    "def\trefs/tags/v1.2.0",
                    "ghi\trefs/tags/v1.10.0",
                    "jkl\trefs/tags/v1.9.0",
                    "mno\trefs/tags/v2.0.0-rc1",
                ]
                .join("\n"),
            )
        }
    }
    let latest = builtins::latest_version(
        &LsRemote,
        "file:///remote",
        std::path::Path::new("/tmp"),
        false,
    );
    assert_eq!(latest, "v2.0.0-rc1");
}

#[test]
fn latest_version_is_empty_when_remote_unavailable() {
    struct Failing;
    impl Operator for Failing {
        fn run(&self, _p: &str, _a: &[&str], _g: &std::path::Path) -> Option<String> {
            None
        }
    }
    assert_eq!(
        builtins::latest_version(
            &Failing,
            "file:///nonexistent",
            std::path::Path::new("/tmp"),
            false
        ),
        ""
    );
}

#[test]
fn render_help_unppescapes_and_substitutes() {
    // Mirrors `docs::parse_docopt`'s order: un-escape \$ and \`, then
    // substitute `$0` -> SCRIPT_NAME. The `$0` substitution runs on the
    // whole document after un-escaping, so a literal `$0` inside a backtick
    // span becomes the script name too (Bash parameter expansion has no
    // span awareness).
    let text = "##? Usage:\n##?    $0 -h\n##?    $0 <context> <arg>\n##?\n##? Arguments:\n##?    arg  in \"\\`$0\\`\"\n";
    let rendered = builtins::render_help(text, "dot", false).unwrap();
    assert!(rendered.contains("dot -h"), "{rendered}");
    assert!(rendered.contains("dot <context> <arg>"));
    assert!(!rendered.contains("$0"));
    assert!(rendered.contains("\"dot\""), "{rendered}");
}

#[test]
fn render_help_of_the_shipped_bin_dot_block() {
    let bin_dot =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../bin/dot")).unwrap();
    let rendered = builtins::render_help(&bin_dot, "dot", false).unwrap();
    assert!(rendered.starts_with("Execute lazy scripts in your dotfiles\n"));
    assert!(rendered.contains("Usage:"));
    assert!(rendered.contains("   dot <context> <script> [<args>...]\n"));
    assert!(rendered.contains("\"${DOTFILES_PATH}/scripts\""));
    assert!(rendered.contains("-h --help"));
    // The shipped Options block ends with the async-update line; the Bash
    // renderer appends the final record (trailing `##?` blank line) after it.
    assert!(
        rendered.contains("   async-update        Same as self-update but asynchronously.\n"),
        "last option line missing from rendered help"
    );
    assert!(rendered.contains("to update.\n"));
    assert!(!rendered.contains('\u{1b}'));
    assert!(!rendered.contains("docopts"));
}

#[test]
fn render_help_tty_paints_backtick_spans_green() {
    let text = "##? Usage:\n##?    $0 <context>\n##?\n##? Arguments:\n##?    context  in \"`${DOTFILES_PATH}/scripts`\"\n";
    let plain = builtins::render_help(text, "dot", false).unwrap();
    let tty = builtins::render_help(text, "dot", true).unwrap();
    assert!(!plain.contains('\u{1b}'));
    assert!(tty.contains("\u{1b}[0;32m"), "tty output gets green spans");
    assert!(
        tty.ends_with("\u{1b}[0m\n"),
        "tty output resets after the last span"
    );
}

#[test]
fn builtins_do_not_require_docopts_or_fzf() {
    let sandbox = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    // `-h` needs the install's own `bin/dot` (`##?` block) — the sandbox
    // carries one so the battery is about docopts/fzf absence, not about
    // help text lookup.
    let bin_dir = sandbox.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    std::fs::write(
        bin_dir.join("dot"),
        "#!/usr/bin/env bash\n##? Skeleton help\n##?\n##? Usage:\n##?    dot -h\n",
    )
    .unwrap();
    for args in [vec!["-v"], vec!["--prefix"], vec!["-h"]] {
        let output = bin()
            .args(&args)
            .env("SLOTH_PATH", sandbox.path())
            .env("DOTLY_PATH", sandbox.path())
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", empty.path())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?} must not fail without docopts/fzf"
        );
    }
}

#[test]
fn no_install_preamble_error_exits_one() {
    let empty = tempfile::tempdir().unwrap();
    let output = bin()
        .args(["-v"])
        .env_remove("SLOTH_PATH")
        .env_remove("DOTLY_PATH")
        .env("HOME", empty.path())
        .current_dir(empty.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Could not find") || stderr.contains("SLOTH_PATH"),
        "preamble error expected, got: {stderr}"
    );
}

#[test]
fn help_text_lookup_reads_the_install_bin_dot() {
    let sandbox = tempfile::tempdir().unwrap();
    let bin_dir = sandbox.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    std::fs::write(
        bin_dir.join("dot"),
        "#!/usr/bin/env bash\n##? Skeleton help\n##?\n##? Usage:\n##?    dot -h\n",
    )
    .unwrap();
    let text = builtins::help_text_for(Some(sandbox.path())).unwrap();
    assert!(text.contains("Skeleton help"));
}

#[test]
fn help_text_lookup_without_install_is_none() {
    assert!(builtins::help_text_for(None).is_none());
}
