//! `sloth-cli` — the single self-contained `sloth` binary (unit 13, issue
//! #342).
//!
//! P1 landed the library core (env-config resolution, the D3/D4 bindings).
//! P2 lands the `dot`/`up` side-pass and the `sloth` runner subcommand;
//! P3/P4 add the native passthroughs and self-update.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use clap::{Arg, ArgAction, Command as ClapCommand};
use sloth_cli::env_config::{resolve_scripts_dir, up_extensions};
use sloth_cli::passthrough::{delegation_env, dot_argv, unmatched_warning, up_argv, up_filter};
use sloth_cli::runner::{self, DelegateEnv, RunnerOutcome};

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() {
        let _ = ClapCommand::new("sloth")
            .version(env!("CARGO_PKG_VERSION"))
            .about("The single self-contained .Sloth binary")
            .get_matches_from(["sloth", "--help"]);
        return ExitCode::SUCCESS;
    }

    match argv[0].as_str() {
        "dot" => run_dot(&argv[1..]),
        "up" => run_up(&argv[1..]),
        "sloth" => run_runner(&argv[1..]),
        "-h" | "--help" | "-V" | "--version" => {
            let matches = clap_command()
                .get_matches_from(std::iter::once("sloth".to_string()).chain(argv.iter().cloned()));
            let _ = matches;
            ExitCode::SUCCESS
        }
        _ => clap_command()
            .try_get_matches_from(std::iter::once("sloth".to_string()).chain(argv.iter().cloned()))
            .map(|_| ExitCode::SUCCESS)
            .unwrap_or_else(|err| {
                let _ = err.print();
                ExitCode::from(2)
            }),
    }
}

/// The declared CLI surface (P2: `dot`, `up`, `sloth`; P3/P4 extend it).
fn clap_command() -> ClapCommand {
    ClapCommand::new("sloth")
        .version(env!("CARGO_PKG_VERSION"))
        .about("The single self-contained .Sloth binary")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            ClapCommand::new("dot")
                .about("Delegate to .Sloth's dot command")
                .arg(Arg::new("args").num_args(0..).action(ArgAction::Append))
                .allow_external_subcommands(true),
        )
        .subcommand(
            ClapCommand::new("up")
                .about("Update all packages through .Sloth's up engine")
                .arg(Arg::new("args").num_args(0..).action(ArgAction::Append))
                .allow_external_subcommands(true),
        )
        .subcommand(
            ClapCommand::new("sloth")
                .about("Run a .Sloth script through the script runner")
                .arg(Arg::new("args").num_args(0..).action(ArgAction::Append))
                .allow_external_subcommands(true),
        )
}

/// Read the process environment the way the delegated children see it.
struct ProcessEnv {
    sloth_path: Option<PathBuf>,
    dotfiles_path: Option<PathBuf>,
    dot_scripts_dir: Option<PathBuf>,
}

fn process_env() -> ProcessEnv {
    let get = |key: &str| std::env::var_os(key).map(PathBuf::from);
    ProcessEnv {
        sloth_path: get("SLOTH_PATH"),
        dotfiles_path: get("DOTFILES_PATH"),
        dot_scripts_dir: get("DOT_SCRIPTS_DIR"),
    }
}

/// Resolve the install root: `SLOTH_PATH`/`DOTLY_PATH` via the workspace's
/// own resolution order, else the cwd walk (`dot_cli::resolve_sloth_path`).
fn install_root(env: &ProcessEnv) -> Option<PathBuf> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let home_dotfiles = home.as_ref().map(|h| h.join(".dotfiles"));
    let dotly = std::env::var_os("DOTLY_PATH").map(PathBuf::from);
    if let Ok(Some(resolution)) = dot_cli::resolve_sloth_path(
        env.sloth_path.as_deref(),
        dotly.as_deref(),
        home_dotfiles.as_deref(),
        &cwd,
    ) {
        return Some(resolution.sloth_path);
    }
    None
}

/// `sloth dot <args…>` — the `bin/dot` side-pass (A3, D3).
///
/// With `DOT_SCRIPTS_DIR` set and carrying the requested
/// `<context>/<script>`, the override wins (D3 first-searched) and the
/// resolved script runs through `dot_cli::dispatch`'s own decision rules
/// (exec-vs-source, argv forwarding, `-h`/`-v`) — the same rules `bin/dot`
/// would apply, so parity holds. Without a match on the override the call
/// delegates to the install's `bin/dot` with argv untouched (A3).
fn run_dot(argv: &[String]) -> ExitCode {
    let env = process_env();
    let Some(root) = install_root(&env) else {
        eprintln!("Error: Could not find where the .Sloth is installed.");
        return ExitCode::from(1);
    };
    let dirs = resolve_scripts_dir(
        env.dot_scripts_dir.as_deref(),
        Some(&root),
        env.dotfiles_path.as_deref(),
    );

    // D3 first-searched: a `<context> <script>` pair the override carries
    // runs from the override directly (the fall-through chain is the
    // install's own bin/dot, below).
    if let (Some(override_root), Some(ctx), Some(script)) =
        (dirs.scripts_dir.as_ref(), argv.first(), argv.get(1))
        && dirs
            .scripts_dir
            .as_ref()
            .is_some_and(|r| r.join("scripts").join(ctx).join(script).is_file())
    {
        return run_override_script(argv, override_root);
    }

    let (program, args) = dot_argv(argv, &root);
    spawn(
        program,
        &args,
        &delegation_env(Some(&root), env.dotfiles_path.as_deref(), None),
    )
}

/// Run a script resolved through `DOT_SCRIPTS_DIR` with `dot_cli::dispatch`'s
/// decision rules (exec-vs-source, argv forwarding, script `-h`/`-v`).
fn run_override_script(argv: &[String], override_root: &Path) -> ExitCode {
    let operator = dot_cli::dispatch::ProcessOperator;
    let tty = std::io::IsTerminal::is_terminal(&std::io::stdout());

    // The override root is the only tree consulted here (D3 first-searched):
    // pass it as the dispatch sloth root and drop the dotfiles tree so the
    // override always wins.
    let outcome = dot_cli::dispatch::run(argv, None, Some(override_root), tty, &operator);
    match outcome {
        dot_cli::dispatch::DispatchOutcome::Exec(plan) => {
            ExitCode::from(dot_cli::dispatch::execute(&plan))
        }
        dot_cli::dispatch::DispatchOutcome::Source(plan) => {
            let content = std::fs::read_to_string(&plan.full_path).unwrap_or_default();
            ExitCode::from(dot_cli::dispatch::source(&plan, &content))
        }
        dot_cli::dispatch::DispatchOutcome::Help(plan) => {
            print!("{}", plan.text);
            ExitCode::SUCCESS
        }
        dot_cli::dispatch::DispatchOutcome::Version(plan) => {
            println!("{}", plan.line);
            ExitCode::SUCCESS
        }
        dot_cli::dispatch::DispatchOutcome::Error { message, exit_code } => {
            eprintln!("{}", dot_cli::dispatch::error_output(&message));
            ExitCode::from(exit_code)
        }
        dot_cli::dispatch::DispatchOutcome::PickerUnavailable { exit_code } => {
            ExitCode::from(exit_code)
        }
    }
}

/// `sloth up <args…>` — the `bin/up` side-pass through the sloth interpreter
/// (D4, D6).
fn run_up(argv: &[String]) -> ExitCode {
    let env = process_env();
    let Some(root) = install_root(&env) else {
        eprintln!("Error: Could not find where the .Sloth is installed.");
        return ExitCode::from(1);
    };

    let raw_extensions = std::env::var_os("DOT_UP_EXTENSIONS");
    let mut forwarded: Vec<String> = argv.to_vec();

    if !has_flag(argv, "--split")
        && let Some(entries) = up_extensions(raw_extensions.as_ref())
    {
        let roots = up_search_roots(&env, &root);
        let filter = up_filter(&entries, &roots);
        for entry in &filter.warned {
            eprintln!("{}", unmatched_warning(entry));
        }
        let mut kept = filter.kept;
        kept.append(&mut forwarded);
        forwarded = kept;
    }

    let (program, args) = up_argv(&forwarded, &root);
    spawn(
        program,
        &args,
        &delegation_env(Some(&root), env.dotfiles_path.as_deref(), None),
    )
}

/// `--split` rides the argv pass-through untouched: its own argv already
/// carries the managers it was given.
fn has_flag(argv: &[String], flag: &str) -> bool {
    argv.iter().any(|arg| arg == flag)
}

/// The roots `DOT_UP_EXTENSIONS` expands `scripts/package/*` against, in D3
/// order: the override, the sloth root, the dotfiles tree.
fn up_search_roots(env: &ProcessEnv, root: &Path) -> Vec<PathBuf> {
    let dirs = resolve_scripts_dir(
        env.dot_scripts_dir.as_deref(),
        Some(root),
        env.dotfiles_path.as_deref(),
    );
    let mut roots: Vec<PathBuf> = Vec::new();
    for candidate in [dirs.scripts_dir, dirs.sloth_path, dirs.dotfiles_path]
        .into_iter()
        .flatten()
    {
        if !roots.contains(&candidate) {
            roots.push(candidate);
        }
    }
    roots
}

/// `sloth sloth <script> [args…]` — the script runner (D7, AC4).
fn run_runner(argv: &[String]) -> ExitCode {
    let env = process_env();
    let root = install_root(&env).unwrap_or_else(|| PathBuf::from("."));
    match runner::run(argv, &root) {
        RunnerOutcome::Exit(code) => ExitCode::from(code),
        RunnerOutcome::Print { text, exit_code } => {
            print!("{text}");
            ExitCode::from(exit_code)
        }
        RunnerOutcome::Delegate {
            program,
            args,
            env: delegate,
        } => spawn_with_runner_env(program, &args, &delegate),
    }
}

/// Spawn a delegated child with the three path variables the Bash preamble
/// exports and the inherited stdio.
fn spawn(
    program: PathBuf,
    args: &[String],
    env: &sloth_cli::passthrough::DelegationEnv,
) -> ExitCode {
    let mut command = Command::new(&program);
    command.args(args);
    if let Some(sloth) = &env.sloth_path {
        command.env("SLOTH_PATH", sloth);
    }
    if let Some(dotly) = &env.dotly_path {
        command.env("DOTLY_PATH", dotly);
    }
    if let Some(dotfiles) = &env.dotfiles_path {
        command.env("DOTFILES_PATH", dotfiles);
    }
    finish(command, &program)
}

fn spawn_with_runner_env(program: PathBuf, args: &[String], env: &DelegateEnv) -> ExitCode {
    let mut command = Command::new(&program);
    command.args(args);
    if env.legacy == Some(true) {
        command.env(runner::LEGACY_FLAG, "true");
    }
    finish(command, &program)
}

fn finish(mut command: Command, program: &Path) -> ExitCode {
    match command.status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(err) => {
            eprintln!("sloth-cli: cannot exec {}: {err}", program.display());
            ExitCode::from(1)
        }
    }
}
