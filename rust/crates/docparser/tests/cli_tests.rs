//! CLI integration tests — `docparser parse` surface (AC2, AC3, exit codes
//! 0/1/2). Written before the implementation (tests-first workflow); the JSON
//! contract pinned here is what units 02/03 consume.
//!
//! Pass-through convention: `--usage-file` and `--help` belong to the CLI;
//! every other token after the options is argv for the matcher (unknown
//! flag-like tokens included). Subcommand-registered flags such as `-h`/
//! `--help` are CLI help; literal `-h` in argv is passed after `--`
//! (`docparser parse --usage-file f -- -h`).

use std::path::Path;
use std::process::Command;

use assert_cmd::assert::OutputAssertExt;
use serde_json::{Value, json};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_docparser"))
}

fn bash_fixture() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/scripts_shell_bash.sh")
        .display()
        .to_string()
}

fn stdout_json(output: &std::process::Output) -> Value {
    serde_json::from_str(&String::from_utf8(output.stdout.clone()).unwrap())
        .expect("stdout must be one JSON document")
}

fn stderr_json(output: &std::process::Output) -> Value {
    serde_json::from_str(&String::from_utf8(output.stderr.clone()).unwrap())
        .expect("stderr must be one JSON document")
}

fn message(json: &Value) -> &str {
    json["message"].as_str().expect("error carries a message")
}

/// AC2a — `docparser parse --help` prints usage and exits 0.
#[test]
fn parse_help_prints_usage_and_exits_zero() {
    let output = bin().args(["parse", "--help"]).output().unwrap();
    let stdout = String::from_utf8(output.stdout.clone()).unwrap();
    output.assert().code(0);
    assert!(stdout.contains("Usage:"), "help must print usage: {stdout}");
}

/// AC2b — unknown top-level flags exit 2.
#[test]
fn unknown_top_level_flag_exits_two() {
    bin().arg("--bogus").assert().code(2);
}

/// AC3a — fixture argv `[test_performance]` matches; JSON reports the matched
/// pattern (`bash test_performance`, third usage line, index 2).
#[test]
fn ac3_fixture_argv_matches_and_reports_pattern() {
    let output = bin()
        .args(["parse", "--usage-file", &bash_fixture(), "test_performance"])
        .output()
        .unwrap();
    let json = stdout_json(&output);

    output.assert().code(0);
    assert_eq!(json["ok"], json!(true));
    assert_eq!(json["pattern_index"], json!(2));
    assert!(
        json["bindings"].is_object(),
        "bindings must be a JSON object"
    );
}

/// AC3b — argv `[--bogusflag]` exits 1 with a no_match JSON error. The flag
/// must reach the matcher (exit 1, not clap's 2) and keep the unknown-flag
/// triage in the message.
#[test]
fn ac3_bogus_flag_exits_one_with_no_match_error() {
    let output = bin()
        .args(["parse", "--usage-file", &bash_fixture(), "--bogusflag"])
        .output()
        .unwrap();
    let json = stderr_json(&output);

    output.assert().code(1);
    assert_eq!(json["ok"], json!(false));
    assert_eq!(json["error"], json!("no_match"));
    assert!(
        message(&json).contains("unknown flag: --bogusflag"),
        "triage must survive in the message: {}",
        message(&json)
    );
}

/// A vocabulary word that matches no pattern is no_match (exit 1), not an
/// unknown-flag triage.
#[test]
fn unmatched_literal_exits_one_with_no_match_error() {
    let output = bin()
        .args(["parse", "--usage-file", &bash_fixture(), "no_such_word"])
        .output()
        .unwrap();
    let json = stderr_json(&output);

    output.assert().code(1);
    assert_eq!(json["error"], json!("no_match"));
    assert!(
        message(&json).contains("matched"),
        "plain no_match message: {}",
        message(&json)
    );
}

/// Declared option flags match through the CLI and bind their alias
/// spellings (`-v` → `--version`); unregistered argv flags pass through
/// without a `--` separator.
#[test]
fn declared_flag_in_argv_matches_and_binds_alias() {
    let output = bin()
        .args(["parse", "--usage-file", &bash_fixture(), "-v"])
        .output()
        .unwrap();
    let json = stdout_json(&output);

    output.assert().code(0);
    assert_eq!(json["ok"], json!(true));
    assert_eq!(json["bindings"]["--version"], json!(true));
}

/// Empty argv matches a pattern whose only requirement is an optional group
/// (`bash [-h | --help]`).
#[test]
fn empty_argv_matches_optional_only_pattern() {
    let output = bin()
        .args(["parse", "--usage-file", &bash_fixture()])
        .output()
        .unwrap();
    let json = stdout_json(&output);

    output.assert().code(0);
    assert_eq!(json["ok"], json!(true));
    assert_eq!(json["pattern_index"], json!(0));
}

/// CLI misuse — `--usage-file` without a value — is a clap error (exit 2).
#[test]
fn missing_usage_file_value_exits_two() {
    bin().arg("parse").arg("--usage-file").assert().code(2);
}

/// CLI misuse — no `--usage-file` at all — is a clap error (exit 2).
#[test]
fn missing_required_usage_file_exits_two() {
    bin().arg("parse").assert().code(2);
}

/// An unreadable usage file is an input error, not a match failure:
/// JSON error on stderr, exit 2.
#[test]
fn unreadable_usage_file_is_input_error() {
    let output = bin()
        .args(["parse", "--usage-file", "/nonexistent/docparser/nope.sh"])
        .output()
        .unwrap();
    let json = stderr_json(&output);

    output.assert().code(2);
    assert_eq!(json["ok"], json!(false));
    assert_eq!(json["error"], json!("io_error"));
}

/// A readable file without a `##?` block cannot be parsed: JSON error on
/// stderr, exit 2.
#[test]
fn file_without_usage_block_is_input_error() {
    let path = std::env::temp_dir().join("docparser_cli_no_usage_block.txt");
    std::fs::write(&path, "# plain text, no ##? block\n").unwrap();
    let output = bin()
        .arg("parse")
        .arg("--usage-file")
        .arg(&path)
        .output()
        .unwrap();
    let json = stderr_json(&output);

    output.assert().code(2);
    assert_eq!(json["error"], json!("parse_error"));
}
