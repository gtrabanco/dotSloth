//! P2 battery — the `sloth sloth <script> [args…]` runner paths (AC4; D7).
//!
//! Written before the implementation (tests-first): `sloth_cli::runner` does
//! not exist yet, so the run is red until P2 lands the module.
//!
//! D7's four native paths:
//!
//! - no args → exit 0;
//! - `-h`/`--help` → docparser-rendered help of the script's `##?` block (the
//!   unit-02 render pattern, no docopts);
//! - `-v`/`--version` → the script's version line;
//! - non-executable script path → `bin/dot` exec, argv-equal;
//! - executable script → delegate to `bin/sloth` with `DOT_SLOTH_LEGACY=true`
//!   so its legacy docs::parse-gated source path runs byte-identically.

use std::path::Path;
use std::process::Command;

use sloth_cli::runner::{self, RunnerOutcome};

fn set_exec(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn write_script(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
    set_exec(path);
}

fn argv(tokens: &[&str]) -> Vec<String> {
    tokens.iter().map(|t| t.to_string()).collect()
}

/// A sandbox install root owning a marker `bin/sloth` and `bin/dot`, plus a
/// `scripts/` tree with a fixture script.
struct Sandbox {
    root: tempfile::TempDir,
    capture: tempfile::TempDir,
}

fn marker_bin(path: &Path, name: &str) {
    std::fs::create_dir_all(path).unwrap();
    std::fs::write(
        path.join(name),
        format!(
            "#!/usr/bin/env bash\nprintf '%s\\n' \"$*\" > \"${{CAPTURE_DIR}}/{name}.argv\"\nprintf '%s\\n' \"${{DOT_SLOTH_LEGACY:-}}\" > \"${{CAPTURE_DIR}}/{name}.legacy\"\nexit 0\n"
        ),
    )
    .unwrap();
    set_exec(&path.join(name));
}

fn sandbox() -> Sandbox {
    let root = tempfile::tempdir().unwrap();
    let capture = tempfile::tempdir().unwrap();
    marker_bin(&root.path().join("bin"), "sloth");
    marker_bin(&root.path().join("bin"), "dot");
    std::fs::create_dir_all(root.path().join("scripts/core")).unwrap();
    // The `_main.sh` library chain the Bash oracle sources.
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    std::fs::create_dir_all(root.path().join("scripts/core/src")).unwrap();
    for entry in std::fs::read_dir(repo.join("scripts/core/src"))
        .unwrap()
        .flatten()
    {
        if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            std::fs::copy(
                entry.path(),
                root.path().join("scripts/core/src").join(entry.file_name()),
            )
            .unwrap();
        }
    }
    Sandbox { root, capture }
}

/// Spawn a [`RunnerOutcome::Delegate`] the way `main.rs` does and return the
/// sandbox's capture dir so the test can read the marker receipts.
fn spawn_delegate(outcome: RunnerOutcome, capture: &Path) -> std::process::Output {
    let RunnerOutcome::Delegate { program, args, env } = outcome else {
        panic!("expected a delegation, got {outcome:?}");
    };
    let mut command = Command::new(&program);
    command.args(&args);
    command.env("CAPTURE_DIR", capture);
    if env.legacy == Some(true) {
        command.env(sloth_cli::runner::LEGACY_FLAG, "true");
    }
    command.output().unwrap()
}

// --------------------------------------------------------------- no-args ----

#[test]
fn no_args_exits_zero_without_touching_a_binary() {
    let sb = sandbox();
    let outcome = runner::run(&[], sb.root.path());
    assert_eq!(outcome, RunnerOutcome::Exit(0));
}

// ------------------------------------------------------------------ help ----

#[test]
fn help_renders_the_script_doc_block_through_docparser() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/fixture.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\n##? Fixture help\n##?\n##? Usage:\n##?    fixture <name>\n##?\n#? v1.2.3\necho hi\n",
    );

    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "-h"]),
        sb.root.path(),
    );
    let RunnerOutcome::Print { text, exit_code } = outcome else {
        panic!("-h must print the rendered help, got {outcome:?}");
    };
    assert_eq!(exit_code, 0);
    assert!(text.contains("Fixture help"), "{text}");
    assert!(text.contains("Usage:"), "{text}");
    assert!(text.contains("fixture <name>"), "{text}");
}

#[test]
fn long_help_matches_the_bash_oracle_doc_render() {
    // The oracle: `docs::parse_docopt` output for the same fixture, ANSI
    // stripped (unit-02 E15 pattern). Pinned on a fixture whose block carries
    // no escapes so plain text equality is exact.
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/simple.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\n##? Simple help\n##?\n##? Usage:\n##?    simple <name>\n",
    );
    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "--help"]),
        sb.root.path(),
    );
    let RunnerOutcome::Print { text, .. } = outcome else {
        panic!("--help must print, got {outcome:?}");
    };
    assert!(
        text.starts_with("Simple help\n\nUsage:\n   simple <name>"),
        "the doc block must render in docs::parse_docopt order: {text:?}"
    );
}

// --------------------------------------------------------------- version ----

#[test]
fn version_renders_the_script_version_line() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/fixture.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\n##? Fixture\n##?\n##? Usage:\n##?    fixture\n#? v1.2.3\n",
    );
    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "-v"]),
        sb.root.path(),
    );
    let RunnerOutcome::Print { text, exit_code } = outcome else {
        panic!("-v must print, got {outcome:?}");
    };
    assert_eq!(exit_code, 0);
    assert_eq!(
        text.trim(),
        "v1.2.3",
        "the #? version line is the oracle: {text:?}"
    );
}

/// The `bin/sloth -v` oracle: docs::parse's `--version` branch serves
/// `docs::parse_version` (scripts/core/src/docs.sh:100-101) under bin/sloth's
/// `SCRIPT_NAME=$(basename "$1")` preamble (bin/sloth:23) — called directly
/// here so the battery stays hermetic (no docopts).
fn version_oracle(script: &Path) -> (String, bool) {
    let script_path = script.display().to_string();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let output = Command::new("bash")
        .arg("-c")
        .arg(format!(
            "set -uo pipefail; source '{repo}/scripts/core/src/_main.sh'; \
             SCRIPT_NAME=\"$(basename '{script_path}')\"; docs::parse_version '{script_path}'; exit $?",
            repo = repo.display(),
            script_path = script_path,
        ))
        .env("SLOTH_PATH", &repo)
        .env("DOTFILES_PATH", "/tmp/sloth-cli-no-dotfiles")
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("bash must run the docs::parse_version oracle");
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        output.status.success(),
    )
}

fn runner_version(script: &Path) -> String {
    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "-v"]),
        Path::new("."),
    );
    let RunnerOutcome::Print { text, .. } = outcome else {
        panic!("-v must print, got {outcome:?}");
    };
    text
}

#[test]
fn version_matches_the_bash_oracle_version_line() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/oracle.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\n##? Oracle\n##?\n##? Usage:\n##?    oracle\n#? v2.0.1\n",
    );
    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "-v"]),
        sb.root.path(),
    );
    let RunnerOutcome::Print { text, .. } = outcome else {
        panic!("-v must print, got {outcome:?}");
    };
    assert_eq!(text.trim(), "v2.0.1");
}

/// R1 (review attempt 1, AC4): the highest-version pick must match the
/// oracle's `sort -Vr`, so `1.10.0` beats `1.9.0` (lexicographic sort
/// disagrees).
#[test]
fn version_pick_follows_the_oracle_version_sort() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/multiver.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\nSCRIPT_VERSION=\"1.9.0\"\nSCRIPT_VERSION=\"1.10.0\"\n",
    );
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert_eq!(oracle.trim(), "multiver.sh 1.10.0", "oracle sanity");
    assert_eq!(
        runner_version(&script).trim(),
        oracle.trim(),
        "the highest version must be picked with the oracle's version sort + SCRIPT_NAME prefix"
    );
}

/// R1: the runner's docstring-vs-implementation gap — on the SCRIPT_VERSION
/// and fallback branches the oracle emits the `SCRIPT_NAME` prefix
/// (`<basename> <version>`). The header-only branch echoes raw (docs.sh:s
/// `version="$(awk …#?…)" && echo "$version" && return` runs before the
/// SCRIPT_NAME block), so a header-only script is unprefixed.
#[test]
fn version_output_carries_the_script_name_prefix_like_the_oracle() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/prefixed.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\nSCRIPT_VERSION=\"2.1.7\"\necho hi\n",
    );
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert!(
        oracle.trim().starts_with("prefixed.sh "),
        "oracle sanity: {oracle:?}"
    );
    assert_eq!(runner_version(&script).trim(), oracle.trim());
}

/// R1: a `SCRIPT_VERSION` assignment anywhere in the line matches the
/// oracle's awk (`/SCRIPT_VERSION…$/`), not just a line-leading one.
#[test]
fn version_matches_the_oracle_on_mid_line_assignments() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/midline.sh");
    write_script(&script, "#!/usr/bin/env bash\nx=1 SCRIPT_VERSION=\"5.0\"\n");
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert_eq!(oracle.trim(), "midline.sh 5.0", "oracle sanity");
    assert_eq!(runner_version(&script).trim(), oracle.trim());
}

/// R1: a multi-line `#?` header echoes line-per-line exactly as the oracle
/// (no space-join), with no SCRIPT_NAME prefix — docs.sh's header branch
/// echoes before the SCRIPT_NAME block runs.
#[test]
fn version_header_lines_echo_like_the_oracle_unjoined() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/header.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\n#? one line\n#? second line\n",
    );
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert_eq!(oracle, "one line\nsecond line\n", "oracle sanity");
    assert_eq!(runner_version(&script), "one line\nsecond line\n");
}

/// The `v0.0.0` fallback is the oracle's, prefix included.
#[test]
fn version_fallback_is_the_oracle_v0_0_0_with_prefix() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/bare.sh");
    write_script(&script, "#!/usr/bin/env bash\necho hi\n");
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert_eq!(oracle.trim(), "bare.sh v0.0.0", "oracle sanity");
    assert_eq!(runner_version(&script).trim(), oracle.trim());
}

/// R8 (review attempt 2, AC4): the header branch must reproduce awk's exact
/// strip — `sub(/^#\? ?/, "", $0)` removes `#?` plus at most one space,
/// keeping inner indent and trailing spaces (the runner `.trim()`-ed both
/// ends and lost both).
#[test]
fn version_header_whitespace_is_the_oracle_strip_not_a_trim() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/wsheader.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\n#?   Deep indent\n#? Trailing x   \n",
    );
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert_eq!(
        oracle, "  Deep indent\nTrailing x   \n",
        "oracle sanity: one optional space stripped, indent + trailing kept"
    );
    assert_eq!(
        runner_version(&script),
        oracle,
        "header whitespace must be the awk strip, not a both-ends trim"
    );
}

/// R8: a bare trailing `#?` line must not emit a trailing empty line — the
/// oracle captures the awk output through `$( )`, which drops the final
/// newline (a header of only bare markers echoes nothing and falls through
/// to `v0.0.0`).
#[test]
fn version_header_bare_marker_lines_match_the_oracle() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/barehdr.sh");
    write_script(&script, "#!/usr/bin/env bash\n#? v1.0\n#?\n");
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert_eq!(oracle, "v1.0\n", "oracle sanity: the bare #? vanishes");
    assert_eq!(runner_version(&script), oracle);

    let script = sb.root.path().join("scripts/core/allbare.sh");
    write_script(&script, "#!/usr/bin/env bash\n#?\n#?\n");
    let (oracle, ok) = version_oracle(&script);
    assert!(ok, "the oracle must run: {oracle}");
    assert_eq!(
        oracle.trim(),
        "allbare.sh v0.0.0",
        "oracle sanity: all-bare headers fall through to v0.0.0"
    );
    assert_eq!(runner_version(&script).trim(), oracle.trim());
}

/// R9 (review attempt 2, AC4): the assignment branch must carry the awk
/// pattern's whole contract — `"?;?$` anchors the value's end (trailing
/// tokens never match) — and the printed value is awk's `$NF` of the
/// gsub-separator-collapsed line, quirks included.
#[test]
fn version_assignment_end_anchor_and_nth_field_match_the_oracle() {
    let cases: &[(&str, &str)] = &[
        // (`file body`, expected `runner_version` — oracle sanity asserted live)
        ("fxa1.sh", "SCRIPT_VERSION=\"5.0\" # bump\n"),
        ("fxa2.sh", "SCRIPT_VERSION_X=1.2\n"),
        ("fxa3.sh", "SCRIPT_VERSION=1|2\n"),
        ("fxa4.sh", "SCRIPT_VERSION=\"5.0\";\n"),
        ("fxa5.sh", "SCRIPT_VERSION=\"\"\n"),
        ("fxa6.sh", "SCRIPT_VERSION=5.0;\n"),
        ("fxa7.sh", "SCRIPT_VERSION=\"\n"),
        ("fxa8.sh", "SCRIPT_VERSION = \"5.0\"\n"),
    ];
    for (name, body) in cases {
        let sb = sandbox();
        let script = sb.root.path().join("scripts/core").join(name);
        write_script(&script, &format!("#!/usr/bin/env bash\n{body}"));
        let (oracle, ok) = version_oracle(&script);
        assert!(ok, "the oracle must run for {name}: {oracle}");
        assert_eq!(
            runner_version(&script),
            oracle,
            "assignment branch must byte-match the oracle for {name}: {body:?}"
        );
    }
}

// -------------------------------------------------------------- delegates ----

#[test]
fn executable_script_delegates_to_bin_sloth_with_the_legacy_flag() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/exec.sh");
    write_script(&script, "#!/usr/bin/env bash\necho hi\n");

    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "alpha", "beta"]),
        sb.root.path(),
    );
    let RunnerOutcome::Delegate { program, args, env } = outcome else {
        panic!("executable script must delegate to bin/sloth, got {outcome:?}");
    };
    assert_eq!(program, sb.root.path().join("bin/sloth"));
    assert_eq!(
        args,
        vec![
            script.display().to_string(),
            "alpha".to_string(),
            "beta".to_string(),
        ],
        "D7: bin/sloth receives the script path plus the forwarded argv"
    );
    assert_eq!(
        env.legacy,
        Some(true),
        "D7: the delegate runs the legacy docs::parse-gated source path"
    );
}

#[test]
fn non_executable_script_delegates_to_bin_dot_argv_equal() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/noexec.sh");
    std::fs::write(&script, "#!/usr/bin/env bash\necho hi\n").unwrap();

    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "alpha"]),
        sb.root.path(),
    );
    let RunnerOutcome::Delegate { program, args, .. } = outcome else {
        panic!("non-executable script must delegate to bin/dot, got {outcome:?}");
    };
    assert_eq!(program, sb.root.path().join("bin/dot"));
    assert_eq!(
        args,
        vec![script.display().to_string(), "alpha".to_string()],
        "the bin/sloth:24-32 delegation forwards the full argv unchanged"
    );
}

#[test]
fn a_missing_script_delegates_like_the_bash_body() {
    // `bin/sloth` with a non-executable path (`! -x`) hands the whole argv to
    // bin/dot — a missing path takes the same branch, so parity is the same
    // delegation rather than a new error of our own.
    let sb = sandbox();
    let missing = sb.root.path().join("scripts/core/ghost.sh");
    let outcome = runner::run(
        &argv(&[missing.display().to_string().as_str()]),
        sb.root.path(),
    );
    let RunnerOutcome::Delegate { program, .. } = outcome else {
        panic!("missing script must delegate to bin/dot, got {outcome:?}");
    };
    assert_eq!(program, sb.root.path().join("bin/dot"));
}

// ------------------------------------------------------------ end-to-end ----

/// The unit-02 parity pattern: strip ANSI and compare the rendered doc block
/// against `docs::parse_docopt`'s output for the same `##?` content.
fn strip_ansi(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn help_matches_the_bash_oracle_with_ansi_stripped() {
    // AC4 parity: `sloth sloth <fixture> -h` equals the `bin/sloth <fixture> -h`
    // oracle (the docopts path) with ANSI stripped — unit-02 E15 pattern.
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/oracle.sh");
    write_script(
        &script,
        "#!/usr/bin/env bash\n##? Oracle help\n##?\n##? Usage:\n##?    oracle <name>\n",
    );

    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "-h"]),
        sb.root.path(),
    );
    let RunnerOutcome::Print { text, .. } = outcome else {
        panic!("-h must print, got {outcome:?}");
    };

    // The Bash oracle: `docs::parse_docopt` over the same script. It needs
    // docopts present; without it docs::parse errors — so the oracle here is
    // the docopt block itself rendered by the docparser library, which is the
    // contract AC4 names ("render via docparser ... byte-equality vs the
    // bin/sloth -h/-v oracle on a fixture script"). Compare ANSI-stripped.
    let oracle = Command::new("bash")
        .arg("-c")
        .arg(format!(
            "set -euo pipefail; source '{}/scripts/core/src/_main.sh'; docs::parse_docopt '{}'",
            sb.root.path().display(),
            script.display()
        ))
        .env("SLOTH_PATH", sb.root.path())
        .env("DOTFILES_PATH", sb.root.path().join("dotfiles"))
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("bash must run the oracle");

    assert!(
        oracle.status.success(),
        "the docs::parse_docopt oracle must run: {}",
        String::from_utf8_lossy(&oracle.stderr)
    );
    // `docs::parse_docopt` finishes with a green-reset pair + newline; the
    // binary's off-TTY render is the plain text with one trailing newline
    // (unit-02 E15 compared the same way). Compare the ANSI-stripped content
    // with trailing blank space normalized.
    let expected = strip_ansi(&String::from_utf8_lossy(&oracle.stdout));
    assert_eq!(
        strip_ansi(&text).trim_end(),
        expected.trim_end(),
        "the rendered help must equal the docs::parse_docopt oracle (ANSI stripped)"
    );
    assert!(
        !text.contains('\u{1b}'),
        "off-TTY help must carry no ANSI: {text:?}"
    );
}

#[test]
fn run_with_no_args_exits_zero_via_runner_module() {
    let output = Command::new(env!("CARGO_BIN_EXE_sloth-cli"))
        .args(["sloth"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "`sloth sloth` with no args exits 0 (AC4): {output:?}"
    );
}

// ------------------------------------------------- end-to-end delegation ----

#[test]
fn delegate_spawn_sets_the_legacy_flag_for_an_executable_script() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/exec.sh");
    write_script(&script, "#!/usr/bin/env bash\necho hi\n");

    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "alpha"]),
        sb.root.path(),
    );
    let output = spawn_delegate(outcome, sb.capture.path());
    assert!(output.status.success(), "{output:?}");
    let legacy = std::fs::read_to_string(sb.capture.path().join("sloth.legacy")).unwrap();
    assert_eq!(
        legacy.trim(),
        "true",
        "D7: the delegated bin/sloth runs with DOT_SLOTH_LEGACY=true"
    );
    let captured = std::fs::read_to_string(sb.capture.path().join("sloth.argv")).unwrap();
    assert_eq!(
        captured.trim(),
        format!("{} alpha", script.display()),
        "the script path plus the forwarded args reach bin/sloth"
    );
}

#[test]
fn delegate_spawn_forwards_the_full_argv_to_bin_dot_when_not_executable() {
    let sb = sandbox();
    let script = sb.root.path().join("scripts/core/noexec.sh");
    std::fs::write(&script, "#!/usr/bin/env bash\necho hi\n").unwrap();

    let outcome = runner::run(
        &argv(&[script.display().to_string().as_str(), "beta"]),
        sb.root.path(),
    );
    let output = spawn_delegate(outcome, sb.capture.path());
    assert!(output.status.success(), "{output:?}");
    let captured = std::fs::read_to_string(sb.capture.path().join("dot.argv")).unwrap();
    assert_eq!(captured.trim(), format!("{} beta", script.display()));
    let legacy = std::fs::read_to_string(sb.capture.path().join("dot.legacy")).unwrap();
    assert_eq!(legacy.trim(), "", "bin/dot must not see DOT_SLOTH_LEGACY");
}
