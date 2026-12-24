//! `sloth-cli` — the single self-contained `sloth` binary (unit 13, issue
//! #342).
//!
//! P1 landed the library core (env-config resolution, the D3/D4 bindings).
//! P2 lands the `dot`/`up` side-pass and the `sloth` runner subcommand;
//! P3 adds the native passthroughs (`open`, `pbcopy`, `pbpaste`); P4 adds
//! self-update.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use clap::{Arg, ArgAction, Command as ClapCommand};
use sloth_cli::clipboard::{self, ClipboardOp, ClipboardOutcome};
use sloth_cli::env_config::{resolve_scripts_dir, up_extensions};
use sloth_cli::launcher::{self, OpenOutcome};
use sloth_cli::passthrough::{delegation_env, dot_argv, unmatched_warning, up_argv, up_filter};
use sloth_cli::runner::{self, DelegateEnv, RunnerOutcome};
use sloth_cli::self_update::{
    self, ReleaseSourceSpec, SelfUpdateOutcome, UpdateOptions, asset_download_url, release_tag_url,
};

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
        "pbcopy" => run_clipboard(ClipboardOp::Copy, &argv[1..]),
        "pbpaste" => run_clipboard(ClipboardOp::Paste, &argv[1..]),
        "open" => run_open(&argv[1..]),
        "self-update" => run_self_update(&argv[1..]),
        // Clap's own `help` subcommand renders the same pages as `--help`
        // with exit 0 (R3, review attempt 1): route it through the same
        // clap machinery instead of the unknown-argv arm's exit 2.
        "help" => {
            let rest: Vec<String> = std::iter::once("sloth".to_string())
                .chain(std::iter::once("help".to_string()))
                .chain(argv[1..].iter().cloned())
                .collect();
            let _ = clap_command().get_matches_from(rest);
            ExitCode::SUCCESS
        }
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

/// The declared CLI surface (P3 adds the three native passthroughs).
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
        .subcommand(
            ClapCommand::new("pbcopy")
                .about("Copy stdin to the system clipboard")
                .arg(Arg::new("args").num_args(0..).action(ArgAction::Append)),
        )
        .subcommand(
            ClapCommand::new("pbpaste")
                .about("Paste the system clipboard to stdout")
                .arg(Arg::new("args").num_args(0..).action(ArgAction::Append)),
        )
        .subcommand(
            ClapCommand::new("open")
                .about("Open a file or URL through the system opener")
                .arg(Arg::new("args").num_args(0..).action(ArgAction::Append)),
        )
        .subcommand(
            ClapCommand::new("self-update")
                .about("Update the sloth binary to the latest release")
                .arg(Arg::new("args").num_args(0..).action(ArgAction::Append)),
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
        // bin/dot:24's unresolvable-install line — stdout, exit 1 (R2). The
        // wording is the installed entrypoint's, not a binary-specific one.
        println!("Error: Could not find the .Sloth source code.");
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
        && override_root
            .join("scripts")
            .join(ctx)
            .join(script)
            .is_file()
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
        // bin/dot:24's unresolvable-install line — stdout, exit 1 (R2): the
        // Python-free runner delegates through bin/dot, so its failure branch
        // is the oracle's too.
        println!("Error: Could not find the .Sloth source code.");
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
        forwarded = filter.kept;
        forwarded.extend(argv.iter().cloned());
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

/// `sloth pbcopy` / `sloth pbpaste` — the native clipboard passthrough
/// (AC5, INV-011).
///
/// The Bash scripts invoked `xclip`/the platform tool through `PATH`, so the
/// lookup uses the inherited `PATH`; a missing tool reports the Bash wording
/// on stdout and exits 0.
fn run_clipboard(op: ClipboardOp, argv: &[String]) -> ExitCode {
    if wants_clap_help(argv) {
        return clap_help(match op {
            ClipboardOp::Copy => "pbcopy",
            ClipboardOp::Paste => "pbpaste",
        });
    }
    let path_var = std::env::var_os("PATH").map(PathBuf::from);
    match clipboard::plan(op, path_var.as_deref()) {
        ClipboardOutcome::Run { program, args } => spawn(program, &args, &Default::default()),
        ClipboardOutcome::Unsupported { message } => {
            println!("{message}");
            ExitCode::SUCCESS
        }
    }
}

/// A subcommand's `--help`/`--version` request: clap owns the response, so the
/// passthrough must not run the real thing (and must not bounce through the
/// shim either).
fn wants_clap_help(argv: &[String]) -> bool {
    argv.iter()
        .any(|arg| matches!(arg.as_str(), "-h" | "--help" | "-V" | "--version"))
}

/// Print clap's own help for `sub` and exit 0.
fn clap_help(sub: &str) -> ExitCode {
    let mut command = clap_command();
    match command.find_subcommand_mut(sub) {
        Some(child) => {
            let _ = child.print_help();
            println!();
        }
        None => {
            let _ = command.print_help();
        }
    }
    ExitCode::SUCCESS
}

/// The env marker the `bin/open` shim exports after it injects the `open`
/// subcommand: set means "already inside the binary", so the binary plans the
/// open directly instead of bouncing back through the shim.
pub const OPEN_BIN_MODE: &str = "open";

/// `sloth open <args…>` — the native launcher passthrough (AC5, INV-011).
///
/// The binary plans the decision itself. When `$SLOTH_PATH/bin/open` is the
/// P3 shim, the plan re-enters it with `SLOTH_BIN_MODE=open` so the shim's
/// own self-exclusion answers (its `type -a open` minus itself keeps user
/// `open` binaries and the linux/cygwin chain identical to the Bash body); the
/// shim sees already-inside, skips its binary-first preamble and serves the
/// body with that exact `FULL_SCRIPT_PATH`. Without a root (or without the
/// shim) the binary's own launcher decides directly.
fn run_closed_open(argv: &[String]) -> ExitCode {
    let root = install_root(&process_env());
    let shim = root.as_ref().map(|root| root.join("bin/open"));
    if let Some(shim) = shim.as_ref().filter(|shim| shim.is_file()) {
        let mut command = Command::new(shim);
        command.args(argv).env("SLOTH_BIN_MODE", OPEN_BIN_MODE);
        return finish(command, shim);
    }

    let self_root = root.unwrap_or_else(|| PathBuf::from("."));
    let path_var = std::env::var_os("PATH").map(PathBuf::from);
    let os = std::env::var("SLOTH_OS").unwrap_or_else(|_| {
        let name = Command::new("uname").arg("-s").output();
        name.ok()
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_default()
    });
    let wsl = std::fs::read_to_string("/proc/version")
        .map(|content| launcher::is_wsl(&content))
        .unwrap_or(false);

    let bin_open = self_root.join("bin/open");
    match launcher::plan(&os, path_var.as_deref(), &bin_open, wsl) {
        OpenOutcome::Run { program, args } => {
            let mut all = args;
            all.extend(argv.iter().cloned());
            spawn(program, &all, &Default::default())
        }
        OpenOutcome::Fail { message, code } => {
            println!(
                "{RED}{message}{RESET}",
                RED = launcher::RED,
                RESET = launcher::RESET
            );
            ExitCode::from(code)
        }
    }
}

/// `sloth open <args…>`: clap owns `--help`/`--version`; everything else is
/// `run_closed_open`.
fn run_open(argv: &[String]) -> ExitCode {
    if wants_clap_help(argv) {
        return clap_help("open");
    }
    run_closed_open(argv)
}

/// The repository whose GitHub Releases the updater consumes (A1).
const UPDATE_REPO_OWNER: &str = "gtrabanco";
const UPDATE_REPO: &str = "dotSloth";

/// `sloth self-update` — the native updater (AC7, S3).
///
/// The A1 asset template resolves against the running platform
/// (`linux`/`darwin` × `x86_64`/`aarch64`); the replaced file is the running
/// binary itself, or `SLOTH_UPDATE_PATH` when a side-by-side install is
/// being updated. A failed check or download prints its reason on stderr and
/// exits 1, leaving the binary untouched.
fn run_self_update(argv: &[String]) -> ExitCode {
    if wants_clap_help(argv) {
        return clap_help("self-update");
    }

    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let install_path = std::env::var_os("SLOTH_UPDATE_PATH")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_else(|| PathBuf::from("sloth"));

    let options = UpdateOptions {
        source: ReleaseSourceSpec {
            listing_url: release_tag_url(UPDATE_REPO_OWNER, UPDATE_REPO),
            download_url: asset_download_url(
                UPDATE_REPO_OWNER,
                UPDATE_REPO,
                &format!("v{current_version}"),
                os,
                arch,
            ),
        },
        current_version,
        target: format!("{os}-{arch}"),
        bin_name: "sloth".to_string(),
        install_path,
        asset_identifier: None,
        show_output: true,
    };

    match self_update::run_update(&options) {
        Ok(outcome) => {
            match &outcome {
                SelfUpdateOutcome::Updated { version } => {
                    println!("sloth updated to v{version}");
                }
                SelfUpdateOutcome::UpToDate { version } => {
                    println!("sloth is already up to date (v{version})");
                }
                SelfUpdateOutcome::Failed { message } => {
                    eprintln!("sloth self-update: {message}");
                }
            }
            ExitCode::from(outcome.exit_code())
        }
        Err(err) => {
            eprintln!("sloth self-update: {err}");
            ExitCode::from(1)
        }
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
