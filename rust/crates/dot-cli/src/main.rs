//! `dot-cli` — the `dot` command as a native Rust CLI (unit 02, issue #237).
//!
//! P1 landed SLOTH_PATH resolution; P2 lands the built-ins (`-v`, `-l`,
//! `--prefix`, `shellenv`, update delegation) and the `-h` help rendered from
//! the shipped `##?` block through the docparser library; P3 lands the
//! dispatch core (`<context> <script>` resolution, exec-vs-source, argv
//! forwarding, script-owned `-h`/`-v`, the picker guard); P4 lands the
//! `completions` subcommand (S3).

use std::io::{IsTerminal, Write};
use std::process::{Command, ExitCode};

use dot_cli::builtins::{self, Env, ProcessOperator};
use dot_cli::completions;
use dot_cli::dispatch::{self, DispatchOutcome, ProcessOperator as DispatchOperator};

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let env = read_env();
    let tty = std::io::stdout().is_terminal();
    let operator = ProcessOperator;

    // `dot completions --shell <preset>` (S3) is a clap subcommand of its own:
    // it runs before the built-in classification so it can never be mistaken
    // for a `<context> <script>` dispatch.
    if let Some(result) = completions::parse_completions(&argv) {
        return match result {
            Ok(preset) => {
                let mut stdout = std::io::stdout().lock();
                match completions::emit(preset, &mut stdout) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(_) => ExitCode::from(1),
                }
            }
            Err(code) => ExitCode::from(u8::try_from(code).unwrap_or(2)),
        };
    }

    if let Some(outcome) = builtins::run(&argv, &env, &operator, tty) {
        if let Some((program, args)) = outcome.exec {
            // Delegated built-ins exec the install's own `bin/dot` with the
            // same argv the Bash chain used (D2), keeping the child's exit
            // code.
            let status = Command::new(&program)
                .args(&args)
                .stdin(std::process::Stdio::inherit())
                .stdout(std::process::Stdio::inherit())
                .stderr(std::process::Stdio::inherit())
                .status();
            return match status {
                Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
                Err(err) => {
                    eprintln!("dot-cli: cannot exec {}: {err}", program.display());
                    ExitCode::from(1)
                }
            };
        }

        let mut stdout = std::io::stdout().lock();
        let mut stderr = std::io::stderr().lock();
        return match builtins::emit(&outcome, &mut stdout, &mut stderr) {
            Ok(code) => {
                let _ = stdout.flush();
                let _ = stderr.flush();
                ExitCode::from(code)
            }
            Err(_) => ExitCode::from(1),
        };
    }

    // Dispatch / picker: the `<context> <script>` path (bin/dot:142-198).
    let dispatch_operator = DispatchOperator;
    let outcome = dispatch::run(
        &argv,
        env.dotfiles_path.as_deref(),
        env.sloth_path.as_deref(),
        tty,
        &dispatch_operator,
    );
    emit_dispatch(outcome)
}

/// Turn a dispatch decision into process behaviour and its exit code.
fn emit_dispatch(outcome: DispatchOutcome) -> ExitCode {
    match outcome {
        DispatchOutcome::Exec(plan) => ExitCode::from(dispatch::execute(&plan)),
        DispatchOutcome::Source(plan) => {
            let content = std::fs::read_to_string(&plan.full_path).unwrap_or_default();
            ExitCode::from(dispatch::source(&plan, &content))
        }
        DispatchOutcome::Help(plan) => {
            let mut stdout = std::io::stdout().lock();
            let _ = stdout.write_all(plan.text.as_bytes());
            let _ = stdout.flush();
            ExitCode::SUCCESS
        }
        DispatchOutcome::Version(plan) => {
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{}", plan.line);
            let _ = stdout.flush();
            ExitCode::SUCCESS
        }
        DispatchOutcome::Error { message, exit_code } => {
            let mut stderr = std::io::stderr().lock();
            let _ = writeln!(stderr, "{}", dispatch::error_output(&message));
            let _ = stderr.flush();
            ExitCode::from(exit_code)
        }
        DispatchOutcome::PickerUnavailable { exit_code } => ExitCode::from(exit_code),
    }
}

/// Read the process environment into the explicit [`Env`] the library tests.
fn read_env() -> Env {
    let get = |key: &str| std::env::var_os(key).map(std::path::PathBuf::from);
    let home = get("HOME");
    let home_dotfiles = home.as_ref().map(|h| h.join(".dotfiles"));
    Env {
        sloth_path: get("SLOTH_PATH"),
        dotly_path: get("DOTLY_PATH"),
        dotfiles_path: get("DOTFILES_PATH"),
        home_dotfiles,
        cwd: std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
        homebrew_sloth: std::env::var("HOMEBREW_SLOTH")
            .map(|v| v == "true")
            .unwrap_or(false),
        default_url: std::env::var("SLOTH_DEFAULT_URL")
            .unwrap_or_else(|_| "git+ssh://git@github.com:gtrabanco/dotSloth.git".to_string()),
        home,
    }
}
