//! `docparser` CLI — parse a `##?` usage block and match argv against it.
//!
//! `docparser parse --usage-file <FILE> [ARGS]...`:
//! - exit 0 — argv matched: one JSON document on stdout
//!   (`{"ok":true,"pattern_index":N,"matched":…,"bindings":{…}}`)
//! - exit 1 — no match: one JSON error on stderr
//!   (`{"ok":false,"error":"no_match","message":…}`); unknown-flag triage
//!   from the matcher is kept in `message`
//! - exit 2 — usage/input errors: clap diagnostics, or a JSON error on
//!   stderr for io/parse failures (`io_error`, `parse_error`)
//!
//! `[ARGS]` are passed through verbatim (flags included). The CLI reserves
//! only `--usage-file`/`-f` and `--help`; literal `-h` inside argv must be
//! given after `--` so clap does not intercept it.

use std::io::Write;
use std::process::ExitCode;

use clap::{Arg, ArgMatches, Command};
use docparser::{MatchError, MatchResult, match_argv, parse};
use serde_json::json;

fn cli() -> Command {
    Command::new("docparser")
        .version("0.1.0")
        .about("Parse docopt-style ##? usage blocks and match argv against them")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("parse")
                .about("Parse a usage block file and match [ARGS] against it")
                .arg(
                    Arg::new("usage-file")
                        .short('f')
                        .long("usage-file")
                        .value_name("FILE")
                        .required(true)
                        .help("Script or text file carrying the ##? usage block"),
                )
                .arg(
                    Arg::new("args")
                        .value_name("ARGS")
                        .num_args(0..)
                        .trailing_var_arg(true)
                        .allow_hyphen_values(true)
                        .help("Argv for the matcher; flag-like tokens pass through"),
                ),
        )
}

fn main() -> ExitCode {
    let matches = match cli().try_get_matches() {
        Ok(matches) => matches,
        // Help/version render to stdout with exit 0; errors to stderr with
        // exit 2. try_get_matches leaves printing to the caller.
        Err(err) => {
            let _ = err.print();
            let code = u8::try_from(err.exit_code()).unwrap_or(1);
            return ExitCode::from(code);
        }
    };
    match matches.subcommand() {
        Some(("parse", sub)) => run_parse(sub),
        _ => unreachable!("subcommand_required(true)"),
    }
}

fn run_parse(sub: &ArgMatches) -> ExitCode {
    let path = sub
        .get_one::<String>("usage-file")
        .expect("usage-file is required");
    let argv: Vec<String> = sub
        .get_many::<String>("args")
        .map(|values| values.cloned().collect())
        .unwrap_or_default();

    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            return json_error(
                2,
                "io_error",
                &format!("cannot read usage file {path}: {err}"),
            );
        }
    };

    let usage = match parse(&text) {
        Ok(usage) => usage,
        Err(err) => {
            return json_error(
                2,
                "parse_error",
                &format!("cannot parse usage block: {err}"),
            );
        }
    };

    match match_argv(&usage.spec, &argv) {
        Ok(MatchResult::Match {
            pattern_index,
            bindings,
            ..
        }) => {
            let document = json!({
                "ok": true,
                "pattern_index": pattern_index,
                "matched": format!("pattern {pattern_index}"),
                "bindings": bindings,
            });
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{document}");
            let _ = stdout.flush();
            ExitCode::SUCCESS
        }
        Err(MatchError::NoMatch) => json_error(1, "no_match", "no usage pattern matched argv"),
        Err(MatchError::UnknownFlag(flag)) => json_error(
            1,
            "no_match",
            &format!("unknown flag: {flag} (no usage pattern matched)"),
        ),
    }
}

/// One JSON error document on stderr, with the requested exit code.
fn json_error(code: u8, error: &str, message: &str) -> ExitCode {
    let document = json!({ "ok": false, "error": error, "message": message });
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "{document}");
    let _ = stderr.flush();
    ExitCode::from(code)
}
