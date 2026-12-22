//! Degenerate usage blocks and repeated-flag semantics — P3 hardening.
//!
//! Written before the hardening implementation (tests-first workflow):
//! degenerate blocks surface as clear parser errors, never as a wrong
//! match; repeated flags and value flags pin the binding contract the
//! README documents for units 02/03.

use std::path::Path;
use std::process::Command;

use assert_cmd::assert::OutputAssertExt;
use docparser::ParseError;
use docparser::matcher::MatchResult;
use serde_json::{Value, json};

fn spec_of(text: &str) -> docparser::UsageSpec {
    docparser::parse(text).expect("parse should succeed").spec
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_docparser"))
}

fn fixture_path(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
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

// --- Degenerate usage blocks -------------------------------------------------

/// Two usage lines asserting different programs is a degenerate block: it is
/// rejected with a clear error, never matched.
#[test]
fn degenerate_program_mismatch_between_patterns_is_rejected() {
    let err =
        docparser::parse("##? prog\n##?\n##? Usage:\n##?   prog run\n##?   other stop\n##?\n")
            .unwrap_err();
    assert!(
        matches!(err, ParseError::ProgramMismatch { .. }),
        "expected ProgramMismatch, got: {err}"
    );
}

/// A usage line without any program token among programful lines is a
/// degenerate block.
#[test]
fn degenerate_pattern_without_program_token_among_others_is_rejected() {
    let err =
        docparser::parse("##? prog\n##?\n##? Usage:\n##?   prog run\n##?   --force\n").unwrap_err();
    assert!(
        matches!(err, ParseError::NoProgramToken),
        "expected NoProgramToken, got: {err}"
    );
}

/// An unbalanced bracket in a usage line is an unhandled construct, not a
/// panic and not a wrong match.
#[test]
fn degenerate_unbalanced_group_bracket_is_construct_error() {
    let err = docparser::parse("##? prog\n##?\n##? Usage:\n##?   prog [a\n").unwrap_err();
    assert!(matches!(err, ParseError::UnhandledConstruct { .. }));
}

/// A lone `...` token is an unhandled construct, not a silent literal.
#[test]
fn degenerate_lone_ellipsis_token_is_rejected() {
    let err = docparser::parse("##? prog\n##?\n##? Usage:\n##?   prog ...\n").unwrap_err();
    assert!(matches!(err, ParseError::UnhandledConstruct { .. }));
}

/// `[-f foo]...` (repeat on a multi-element group) is an unhandled construct.
#[test]
fn degenerate_multi_element_repeated_group_is_rejected() {
    let err = docparser::parse("##? prog\n##?\n##? Usage:\n##?   prog [-f foo]...\n").unwrap_err();
    assert!(matches!(err, ParseError::UnhandledConstruct { .. }));
}

// --- Repeated flags and value flags (binding contract pin) --------------------

/// Repeating a value flag keeps the last value under the canonical spelling,
/// its `<arg>` key, and the argument name.
#[test]
fn repeated_value_flag_last_value_wins() {
    let spec = spec_of(include_str!("../tests/fixtures/scripts_package_add.sh"));
    let argv: Vec<String> = ["--pkgmgr", "cargo", "--pkgmgr", "brew", "ripgrep"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let match_result = docparser::match_argv(&spec, &argv);
    assert!(matches!(match_result, Ok(MatchResult::Match { .. })));
    if let Ok(MatchResult::Match { bindings, .. }) = match_result {
        assert_eq!(
            bindings.get("--pkgmgr").and_then(|b| b.as_str()),
            Some("brew")
        );
        assert_eq!(
            bindings.get("<package_manager>").and_then(|b| b.as_str()),
            Some("brew")
        );
    }
}

// --- CLI hardening -------------------------------------------------------------

/// The short `-f` spelling of `--usage-file` loads the fixture.
#[test]
fn short_f_flag_loads_usage_file() {
    let output = bin()
        .args([
            "parse",
            "-f",
            &fixture_path("scripts_shell_bash.sh"),
            "test_performance",
        ])
        .output()
        .unwrap();
    let json = stdout_json(&output);
    output.assert().code(0);
    assert_eq!(json["ok"], json!(true));
}

/// A repeated flag binds its count per spelling through the CLI.
#[test]
fn repeated_flag_cli_binds_count() {
    let output = bin()
        .args([
            "parse",
            "-f",
            &fixture_path("scripts_shell_bash.sh"),
            "-v",
            "-v",
        ])
        .output()
        .unwrap();
    let json = stdout_json(&output);
    output.assert().code(0);
    assert_eq!(json["ok"], json!(true));
    let _ = &json;
    assert_eq!(json["bindings"]["-v"], json!(2));
}

/// A degenerate usage block reaches the CLI as a `parse_error` on stderr
/// with exit 2, not as a match.
#[test]
fn cli_degenerate_usage_block_reports_parse_error() {
    let path = std::env::temp_dir().join("docparser_cli_degenerate_program_mismatch.txt");
    std::fs::write(&path, "##? Usage:\n##?   prog run\n##?   other stop\n").unwrap();
    let output = bin()
        .arg("parse")
        .arg("--usage-file")
        .arg(&path)
        .output()
        .unwrap();
    let json = stderr_json(&output);
    output.assert().code(2);
    assert_eq!(json["ok"], json!(false));
    assert_eq!(json["error"], json!("parse_error"));
}

/// Empty argv against a block whose lines all require flags or words is
/// `no_match` (exit 1) — the loader fixture has no bare `loader` line.
#[test]
fn degenerate_empty_argv_against_required_flags_is_no_match() {
    let output = bin()
        .args([
            "parse",
            "--usage-file",
            &fixture_path("scripts_core_loader.sh"),
        ])
        .output()
        .unwrap();
    let json = stderr_json(&output);
    output.assert().code(1);
    assert_eq!(json["error"], json!("no_match"));
}
