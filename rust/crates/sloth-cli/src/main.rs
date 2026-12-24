//! `sloth-cli` — the single self-contained `sloth` binary (unit 13, issue
//! #342). P1 lands the library core (env-config resolution, the D3/D4
//! bindings); the `dot`/`up`/`sloth`/passthrough subcommands land in P2/P3
//! and self-update in P4.

use std::process::ExitCode;

use clap::Command;

fn main() -> ExitCode {
    Command::new("sloth-cli")
        .version("0.1.0")
        .about("The single self-contained .Sloth binary")
        .arg_required_else_help(true)
        .get_matches();

    // No subcommands exist yet (P2+); clap's `arg_required_else_help` makes
    // every invocation beyond `--help`/`--version` print help and exit 2.
    ExitCode::from(2)
}
