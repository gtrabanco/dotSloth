//! `dot` built-ins and help rendering — the Rust port of `bin/dot`'s own
//! surface (`bin/dot:43-92`) plus the `docs::parse_docopt` help renderer
//! (`scripts/core/src/docs.sh:26-55`), reproduced byte-for-byte.
//!
//! Two kinds of work live here:
//!
//! - **Pure helpers** (`classify`, `current_version`, `latest_version`,
//!   `render_help`) take their external dependencies through [`Operator`] and
//!   plain values, so unit tests drive them without git, brew or a TTY.
//! - **Runtime entry** ([`run`]) resolves the install root, dispatches the
//!   built-in and delegates the deep-Bash paths (update chain, loader
//!   shellenv) to `${SLOTH_PATH}/bin/dot`, exactly as `bin/dot` does today
//!   (D2: those stay Bash-owned).
//!
//! Help parity (AC1/AC3): the text `docs::parse_docopt` emits for `bin/dot` is
//! reproduced. The Bash renderer runs the `##?` block through `awk` with
//! `` ` `` as the record separator, alternating a green prefix on every
//! second record, then resets with `\u{1b}[0m` after the final one. When stdout
//! is not a TTY the Bash `awk` still paints (the escapes never depended on a
//! terminal), so the *TTY-aware* fallback AC3 describes is implemented here:
//! plain text off-TTY, green spans on a TTY. The docopt block itself is
//! parsed with the `docparser` library — never `docopts` (D1).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use docparser::parse;

use crate::resolve::{Resolution, resolve_sloth_path};

/// ANSI color codes, matching `scripts/core/src/{output,docs}.sh`.
pub const RED: &str = "\u{1b}[0;31m";
pub const GREEN: &str = "\u{1b}[0;32m";
pub const NORMAL: &str = "\u{1b}[0m";

/// `SLOTH_SCRIPT_BASE_NAME` (`scripts/core/src/_main.sh:5`) — the prefix
/// scripts use when rendering their own help.
pub const SCRIPT_BASE_NAME: &str = "dot";

/// Minimal `$0` value when the CLI renders its own help.
pub const SCRIPT_NAME: &str = "dot";

/// What the argv shape means for `dot`'s own dispatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Builtin {
    /// `-h` / `--help`
    Help,
    /// `-v` / `--version`
    Version,
    /// `-l` / `--latest`
    Latest,
    /// `--prefix`
    Prefix,
    /// `shellenv`
    Shellenv,
    /// `self-update` / `update`; `only` mirrors `args::total_is 1`
    SelfUpdate { only: bool },
    /// `async-update` (delegated only when it is the whole argv)
    AsyncUpdate,
    /// `<context> <script>` — P3 dispatch
    Dispatch,
    /// no args / one arg — P3 picker
    Picker,
}

/// Classify argv (program name already stripped) exactly as `bin/dot`'s
/// `if/elif` chain does: the built-ins only fire when they are the whole
/// argv (the `args::total_is 1` gates), except `shellenv`, which gates on
/// the first argument and any argument count.
pub fn classify(argv: &[String]) -> Builtin {
    let total = argv.len();
    let first = argv.first().map(String::as_str).unwrap_or("");

    if first == "-h" || first == "--help" {
        return Builtin::Help;
    }
    if first == "-v" || first == "--version" {
        return Builtin::Version;
    }
    if first == "-l" || first == "--latest" {
        return Builtin::Latest;
    }
    if (first == "self-update" || first == "update") && total == 1 {
        return Builtin::SelfUpdate { only: true };
    }
    if (first == "self-update" || first == "update") && total != 1 {
        return Builtin::SelfUpdate { only: false };
    }
    if first == "async-update" && total == 1 {
        return Builtin::AsyncUpdate;
    }
    if first == "--prefix" && total == 1 {
        return Builtin::Prefix;
    }
    if first == "shellenv" {
        return Builtin::Shellenv;
    }

    match total {
        0 | 1 => Builtin::Picker,
        _ => Builtin::Dispatch,
    }
}

/// The environment `dot` runs in, split out so tests can pin it.
pub struct Env {
    pub sloth_path: Option<PathBuf>,
    pub dotly_path: Option<PathBuf>,
    pub dotfiles_path: Option<PathBuf>,
    pub home_dotfiles: Option<PathBuf>,
    pub cwd: PathBuf,
    /// `${HOMEBREW_SLOTH:-false}` — brew-managed installs read version/latest
    /// through `brew` instead of `git`.
    pub homebrew_sloth: bool,
    /// `${SLOTH_DEFAULT_URL}` — the remote `-l` queries (`sloth_update.sh`).
    pub default_url: String,
    /// `${HOME}` — used by the loader shellenv passthrough.
    pub home: Option<PathBuf>,
}

/// The subprocess boundary for the two git-backed built-ins. A real
/// implementation runs the command; tests inject fixed output. `git_dir` is
/// the resolved install root passed as `git -C <dir>`.
pub trait Operator {
    /// Run `program` with `args` and return stdout, or `None` when the
    /// command could not be spawned or exited non-zero.
    fn run(&self, program: &str, args: &[&str], git_dir: &Path) -> Option<String>;
}

/// The production operator: spawns the process, discards stderr, returns
/// stdout on exit 0 only — the same "quiet failure" the Bash wrappers show
/// (`git::git` and friends swallow stderr and let `2> /dev/null` hide it).
pub struct ProcessOperator;

impl Operator for ProcessOperator {
    fn run(&self, program: &str, args: &[&str], _git_dir: &Path) -> Option<String> {
        let output = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8(output.stdout).ok()
    }
}

/// The git argument vector for a `/scripts/core`-style install root:
/// `git -C <sloth_path> describe --tags --abbrev=0`.
fn git_args<'a>(subcommand: &[&'a str], sloth_path: &'a Path) -> Vec<String> {
    let mut args = vec!["-C".to_string(), sloth_path.display().to_string()];
    args.extend(subcommand.iter().map(|s| s.to_string()));
    args
}

/// `sloth_update::get_current_version` — `git -C $SLOTH_PATH describe --tags
/// --abbrev=0`; brew installs read `brew list gtrabanco/tools/dot --versions`
/// and print the last field as `v<version>`. Returns the empty string when
/// the command yields nothing (INV-018 parity: `bin/dot -v` prints
/// `.Sloth ` with exit 0).
pub fn current_version(operator: &dyn Operator, sloth_path: &Path, homebrew_sloth: bool) -> String {
    if homebrew_sloth {
        let out = operator
            .run(
                "brew",
                &["list", "gtrabanco/tools/dot", "--versions"],
                sloth_path,
            )
            .unwrap_or_default();
        return out
            .split_whitespace()
            .last()
            .map(|v| format!("v{v}"))
            .unwrap_or_default();
    }
    let args = git_args(&["describe", "--tags", "--abbrev=0"], sloth_path);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    operator
        .run("git", &refs, sloth_path)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// `sloth_update::get_latest_stable_version` — `git::remote_latest_tag_version`
/// equivalent: `git -C <sloth_path> ls-remote --tags --refs <url> 'v*.*.*'`,
/// then take the highest tag in version order. Returns the empty string when
/// the remote is unreachable (the Bash `awk` pipeline then prints nothing).
pub fn latest_version(
    operator: &dyn Operator,
    remote_url: &str,
    sloth_path: &Path,
    homebrew_sloth: bool,
) -> String {
    if homebrew_sloth {
        // `brew info gtrabanco/tools/dot` last field — keep the same shape.
        let out = operator
            .run("brew", &["info", "gtrabanco/tools/dot"], sloth_path)
            .unwrap_or_default();
        let first = out.lines().next().unwrap_or("");
        return first
            .split_whitespace()
            .last()
            .map(|s| s.trim_matches(|c: char| c == ',' || c == '|').to_string())
            .unwrap_or_default();
    }
    if remote_url.is_empty() {
        return String::new();
    }
    let args = git_args(
        &["ls-remote", "--tags", "--refs", remote_url, "v*.*.*"],
        sloth_path,
    );
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(out) = operator.run("git", &refs, sloth_path) else {
        return String::new();
    };
    out.lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter_map(|refname| refname.strip_prefix("refs/tags/"))
        .max_by(|a, b| version_cmp(a, b))
        .unwrap_or("")
        .to_string()
}

/// `sort -V`-style ordering for `v`-prefixed version tags: split on `.` and
/// compare numeric components numerically, string components lexically.
/// Public so sibling crates share one comparator with the Bash `sort -V`
/// contract (unit 13 R1's runner pick reuses it).
pub fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |s: &str| -> Vec<VersionPart> {
        s.trim_start_matches('v')
            .split('.')
            .map(VersionPart::from)
            .collect()
    };
    let (pa, pb) = (parse(a), parse(b));
    for i in 0..pa.len().max(pb.len()) {
        let (a_part, b_part) = (pa.get(i), pb.get(i));
        let ord = match (a_part, b_part) {
            (Some(x), Some(y)) => x.cmp(y),
            (Some(_), None) => std::cmp::Ordering::Greater,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (None, None) => std::cmp::Ordering::Equal,
        };
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    std::cmp::Ordering::Equal
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum VersionPart {
    Numeric(u64),
    Text(String),
}

impl From<&str> for VersionPart {
    fn from(raw: &str) -> Self {
        match raw.parse::<u64>() {
            Ok(n) => VersionPart::Numeric(n),
            Err(_) => VersionPart::Text(raw.to_string()),
        }
    }
}

// ------------------------------------------------------------------- help --

/// The rendered help text from a script's raw `##?` block.
///
/// The renderer is the whole `docs::parse_docopt` transformation, in the
/// same order:
/// 1. collect the `##?` lines (`docs::parse_full_docopt`),
/// 2. un-escape `\$` → `$` and `` \` `` → `` ` ``,
/// 3. substitute `$0` → the script name (the Bash default is `$SCRIPT_NAME`
///    or the script path when unset),
/// 4. paint backtick spans green when `tty` is true; off-TTY the AC3
///    plain-text fallback applies.
///
/// Returns `None` when the text carries no usable usage block (`docparser`
/// rejects the block) — the CLI then falls back to the clap-rendered help
/// rather than printing a wrong help page.
pub fn render_help(text: &str, script_name: &str, tty: bool) -> Option<String> {
    // The docparser library validates the block (a wrong block must never be
    // rendered as something right).
    parse(text).ok()?;

    let lines = docparser::extract_doc_lines(text);
    let mut doc = lines.join("\n");

    // `docs::parse_docopt`: `doc="${doc//\$/\$}"` unescapes `\$` and
    // `` \` `` before the highlighting pass.
    doc = doc.replace("\\$", "$").replace("\\`", "`");
    doc = doc.replace("$0", script_name);

    // The highlighting pass splits on backtick and alternates a green prefix
    // on every second record; the reset lands after the last record.
    let mut out = String::new();
    let mut in_backtick = false;
    for (index, chunk) in doc.split('`').enumerate() {
        if index > 0 {
            in_backtick = !in_backtick;
            if tty {
                out.push_str(if in_backtick { GREEN } else { NORMAL });
            }
        }
        out.push_str(chunk);
    }
    if tty {
        out.push_str(NORMAL);
    } else if in_backtick {
        // odd number of backticks: the Bash awk leaves the trailing record
        // open; keep the plain text (the AC3 fallback).
    }
    Some(format!("{out}\n"))
}

/// Read the `bin/dot` file of a resolved install and return its raw text —
/// the carrier of `dot`'s own `##?` block.
pub fn help_text_for(sloth_path: Option<&Path>) -> Option<String> {
    let root = sloth_path?;
    std::fs::read_to_string(root.join("bin/dot")).ok()
}

// ------------------------------------------------------------- runtime CLI --

/// The error message `output::error` prints, in the shape `docs.sh` uses.
pub fn error_line(message: &str) -> String {
    format!("{GREEN} > {RED}{message}{NORMAL}")
}

/// Everything `run` needs to execute a built-in and return an exit code.
pub struct Outcome {
    pub exit_code: u8,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    /// When set, the caller should `exec` the command instead of printing.
    pub exec: Option<(PathBuf, Vec<String>)>,
}

impl Outcome {
    fn ok(stdout: Option<String>) -> Self {
        Self {
            exit_code: 0,
            stdout,
            stderr: None,
            exec: None,
        }
    }
    fn error(message: &str) -> Self {
        Self {
            exit_code: 1,
            stdout: None,
            stderr: Some(error_line(message)),
            exec: None,
        }
    }
}

/// Resolve the install root from a raw environment view.
fn resolve_env(env: &Env) -> Result<Resolution, &'static str> {
    match resolve_sloth_path(
        env.sloth_path.as_deref(),
        env.dotly_path.as_deref(),
        env.home_dotfiles.as_deref(),
        &env.cwd,
    )? {
        Some(resolution) => Ok(resolution),
        None => Err("Could not find the .Sloth source code."),
    }
}

/// Execute the built-in side of `dot`'s argv. Returns `None` when the argv is
/// not a built-in (P3 dispatch/picker handles those) or when the built-in
/// needs the dispatch stage (`self-update extra`).
pub fn run(argv: &[String], env: &Env, operator: &dyn Operator, tty: bool) -> Option<Outcome> {
    let builtin = classify(argv);

    // Help needs the install root to find the produced `bin/dot` block; the
    // preamble error stays the same for every built-in.
    let resolution = match resolve_env(env) {
        Ok(resolution) => resolution,
        Err(message) => {
            if matches!(builtin, Builtin::Dispatch | Builtin::Picker) {
                return None;
            }
            return Some(Outcome::error(message));
        }
    };
    let sloth = resolution.sloth_path.as_path();

    match builtin {
        Builtin::Help => {
            let text = help_text_for(Some(sloth)).unwrap_or_default();
            let rendered = render_help(&text, SCRIPT_NAME, tty)?;
            Some(Outcome::ok(Some(rendered)))
        }
        Builtin::Version => {
            let version = current_version(operator, sloth, env.homebrew_sloth);
            Some(Outcome::ok(Some(format!(".Sloth {version}\n"))))
        }
        Builtin::Latest => {
            let latest = latest_version(operator, &env.default_url, sloth, env.homebrew_sloth);
            Some(Outcome::ok(Some(format!(".Sloth v{latest}\n"))))
        }
        Builtin::Prefix => Some(Outcome::ok(Some(format!("{}\n", sloth.display())))),
        Builtin::Shellenv => Some(Outcome {
            exit_code: 0,
            stdout: None,
            stderr: None,
            exec: Some((
                sloth.join("bin/dot"),
                vec!["core".into(), "loader".into(), "shellenv".into()],
            )),
        }),
        Builtin::SelfUpdate { only: true } => Some(Outcome {
            exit_code: 0,
            stdout: None,
            stderr: None,
            exec: Some((sloth.join("bin/dot"), vec!["core".into(), "update".into()])),
        }),
        Builtin::AsyncUpdate => Some(Outcome {
            exit_code: 0,
            stdout: None,
            stderr: None,
            exec: Some((
                sloth.join("bin/dot"),
                vec!["core".into(), "update".into(), "--async".into()],
            )),
        }),
        Builtin::SelfUpdate { only: false } | Builtin::Dispatch | Builtin::Picker => None,
    }
}

/// Write an [`Outcome`]'s streams to the given writers and return its exit
/// code. Kept separate so `main.rs` owns the process plumbing and tests can
/// inspect the outcome without spawning.
pub fn emit(
    outcome: &Outcome,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> std::io::Result<u8> {
    if let Some(text) = &outcome.stdout {
        stdout.write_all(text.as_bytes())?;
    }
    if let Some(text) = &outcome.stderr {
        stderr.write_all(text.as_bytes())?;
        stderr.write_all(b"\n")?;
    }
    Ok(outcome.exit_code)
}
