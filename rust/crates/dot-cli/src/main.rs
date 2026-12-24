//! `dot-cli` — the `dot` command as a native Rust CLI (unit 02, issue #237).
//!
//! P1 landed SLOTH_PATH resolution; P2 lands the built-ins (`-v`, `-l`,
//! `--prefix`, `shellenv`, update delegation) and the `-h` help rendered from
//! the shipped `##?` block through the docparser library. Dispatch
//! (`<context> <script>`), the picker and completions arrive in P3/P4.

use std::io::{IsTerminal, Write};
use std::process::{Command, ExitCode};

use dot_cli::builtins::{self, Env, ProcessOperator};

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let env = read_env();
    let tty = std::io::stdout().is_terminal();
    let operator = ProcessOperator;

    match builtins::run(&argv, &env, &operator, tty) {
        Some(outcome) => {
            if let Some((program, args)) = outcome.exec {
                // Delegated built-ins exec the install's own `bin/dot` with
                // the same argv the Bash chain used (D2), keeping the child's
                // exit code.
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
            match builtins::emit(&outcome, &mut stdout, &mut stderr) {
                Ok(code) => {
                    let _ = stdout.flush();
                    let _ = stderr.flush();
                    ExitCode::from(code)
                }
                Err(_) => ExitCode::from(1),
            }
        }
        None => {
            // P3 replaces this with dispatch/picker; until then the argv that
            // reaches dispatch is reported the way the Bash missing-script
            // path does.
            let message = "The script doesn't exist";
            let mut stderr = std::io::stderr().lock();
            let _ = writeln!(stderr, "{}", builtins::error_line(message));
            ExitCode::from(1)
        }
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
