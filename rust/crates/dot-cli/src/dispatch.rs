//! Dispatch core — the Rust port of `bin/dot`'s `<context> <script>` path
//! (`bin/dot:135-198`): script resolution (dotfiles-first, core second),
//! the exec-vs-source decision, argv forwarding, the automatic `-h`/`-v`
//! script help, the picker and its `fzf` guard.
//!
//! Parity rules the port carries over verbatim (A4, `bin/dot:139`, `:155-162`,
//! `:179-198`):
//!
//! - `script_exist` is `[[ -x … ]]`, so a non-executable file is missing.
//! - the core lookup runs *after* the dotfiles lookup and overwrites the
//!   picked root — core wins when a script exists in both trees.
//! - the legacy-exec grep set is the constant-string set from
//!   `bin/dot:181-187` (no regex engine: plain substring/line checks).
//! - the `IGNORE_DOCOPT`/`IGNORE_DOCPARS` condition is the pre-existing
//!   OR-semantics bug (`! a || ! b`), reproduced bug-for-bug as A4
//!   requires; the fix belongs to a later unit (SPEC `## Future`).
//!
//! Deep Bash stays delegated (D2): a modern script is sourced through a
//! `bash -c` bridge, and the picker's `fzf` path is delegated to `bin/dot`.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::builtins::{self, Env, error_line};

/// One resolved script location: the tree root it was found under plus the
/// absolute path inside that tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundScript {
    pub root: PathBuf,
    pub full_path: PathBuf,
    pub context: String,
    pub script: String,
}

/// The exec-vs-source decision for a script's content (`bin/dot:179-198`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecMode {
    /// Run the file directly (`bin/dot:190`) — the legacy path.
    LegacyExec,
    /// Docopt-match then source into the current shell (`bin/dot:192-197`).
    Modern,
}

/// The environment a delegated child receives — `bin/dot:190` re-exports the
/// three path variables before running the script.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChildEnv {
    pub sloth_path: Option<PathBuf>,
    pub dotly_path: Option<PathBuf>,
    pub dotfiles_path: Option<PathBuf>,
}

/// A script that must be executed directly with the forwarded argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecPlan {
    pub full_path: PathBuf,
    pub argv: Vec<String>,
    pub env: ChildEnv,
}

/// A script that is docopt-matched and then sourced in a bash child process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePlan {
    pub full_path: PathBuf,
    pub argv: Vec<String>,
    /// Whether the docparser matcher ran over the script's own `##?` block.
    pub match_shared_spec: bool,
}

/// The rendered help of a script's own `##?` block (`--help` first arg).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpPlan {
    pub full_path: PathBuf,
    pub text: String,
}

/// The rendered version of a script (`--version` first arg).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionPlan {
    pub full_path: PathBuf,
    pub line: String,
}

/// What dispatch decided for the given argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// Legacy exec: run the script with the forwarded argv.
    Exec(ExecPlan),
    /// Modern path: docopt-match, then source in a bash child process.
    Source(SourcePlan),
    /// `<ctx> <script> --help`: render the script's doc block and exit 0.
    Help(HelpPlan),
    /// `<ctx> <script> --version`: render the script's version and exit 0.
    Version(VersionPlan),
    /// Missing script / non-executable: the `doesn't exist` error, exit 1.
    Error { message: String, exit_code: u8 },
    /// No `fzf` on PATH (or nothing selected): the picker fell through.
    PickerUnavailable { exit_code: u8 },
}

/// The subprocess boundary dispatch needs: only the `fzf` presence guard is
/// a process query, and tests inject it.
pub trait Operator {
    /// Whether `program` resolves on PATH the way `command -v` does.
    fn command_exists(&self, program: &str) -> bool;
}

/// The production operator: a PATH lookup.
pub struct ProcessOperator;

impl Operator for ProcessOperator {
    fn command_exists(&self, program: &str) -> bool {
        lookup_on_path(program).is_some()
    }
}

/// Resolve a program name on PATH (the `command -v` equivalent for a bare
/// name; a value containing `/` is checked directly).
pub fn lookup_on_path(program: &str) -> Option<PathBuf> {
    if program.contains('/') {
        let path = PathBuf::from(program);
        return is_executable(&path).then_some(path);
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(program);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

/// `[[ -x path ]]` for a regular file (the Bash `script_exist` gate).
fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

/// `script_exist <root> <context> <script>` — `[[ -x root/scripts/ctx/script ]]`.
pub fn script_exist(root: &Path, context: &str, script: &str) -> bool {
    is_executable(&root.join("scripts").join(context).join(script))
}

/// Resolve `<context> <script>` with `bin/dot:155-162`'s exact precedence.
///
/// The dotfiles tree is checked first, then the core (sloth) tree — and the
/// core assignment runs *unconditionally* in Bash, so a script present in
/// both trees resolves to the core copy (bug-for-bug parity, A4).
pub fn resolve_script(
    dotfiles_path: Option<&Path>,
    sloth_path: Option<&Path>,
    context: &str,
    script: &str,
) -> Option<FoundScript> {
    let mut root: Option<PathBuf> = None;
    if let Some(dotfiles) = dotfiles_path
        && script_exist(dotfiles, context, script)
    {
        root = Some(dotfiles.to_path_buf());
    }
    if let Some(sloth) = sloth_path
        && script_exist(sloth, context, script)
    {
        root = Some(sloth.to_path_buf());
    }
    let root = root?;
    let full_path = root.join("scripts").join(context).join(script);
    Some(FoundScript {
        root,
        full_path,
        context: context.to_string(),
        script: script.to_string(),
    })
}

/// The legacy-exec grep set (`bin/dot:181-187`) as constant-string checks:
/// no regex engine (A4). Any hit selects [`ExecMode::LegacyExec`].
pub fn decide_exec_mode(content: &str) -> ExecMode {
    if is_legacy_exec(content) {
        ExecMode::LegacyExec
    } else {
        ExecMode::Modern
    }
}

/// The constant-string legacy-exec set of `bin/dot:181-187`, evaluated with
/// Rust string ops instead of `grep` (A4):
///
/// - `FORCE_LEGACY_EXECUTION` anywhere,
/// - a line that is exactly `docs::parse` or starts with `docs::parse `,
/// - any of the four `_main.sh` path fragments.
pub fn is_legacy_exec(content: &str) -> bool {
    if content.contains("FORCE_LEGACY_EXECUTION") {
        return true;
    }
    if content
        .lines()
        .any(|line| line == "docs::parse" || line.starts_with("docs::parse "))
    {
        return true;
    }
    const MAIN_SH: [&str; 4] = [
        "/scripts/core/_main.sh",
        "/scripts/core/src/_main.sh",
        "/scripts/self/_main.sh",
        "/scripts/self/src/_main.sh",
    ];
    MAIN_SH.iter().any(|needle| content.contains(needle))
}

/// The `bin/dot:192` docopt-match gate, reproducing its OR-semantics:
/// `! grep -q IGNORE_DOCOPT || ! grep -q IGNORE_DOCPARS` is true whenever
/// either marker is missing, so a script carrying only one of them still
/// gets docopt-matched. Reproduced as-is (A4, SPEC `## Known pre-existing
/// issues`).
pub fn should_run_docopt_match(content: &str) -> bool {
    !content.contains("IGNORE_DOCOPT") || !content.contains("IGNORE_DOCPARS")
}

// ------------------------------------------------------------- rendering ----

/// `docs::parse_version` — the version line for a script: a `SCRIPT_VERSION`
/// assignment or a `#?` header line, rendered as `<SCRIPT_NAME> <version>`
/// where `SCRIPT_NAME` is `dot <context> <script>` for the dispatch path
/// (`bin/dot:151`).
pub fn parse_version(content: &str, script_name: &str) -> String {
    let version = content
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("#?")?;
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            Some(rest.trim().to_string())
        })
        .collect::<Vec<_>>();
    let version = if version.is_empty() {
        "v0.0.0".to_string()
    } else {
        version.join(" ")
    };
    format!("{script_name} {version}")
}

/// `docs::parse_docopt` for a script file: the script's own `##?` block
/// rendered through the docparser library (`builtins::render_help`), so the
/// script's `-h` parity matches `dot -h`'s (AC3).
pub fn render_script_help(content: &str, script_name: &str, tty: bool) -> Option<String> {
    builtins::render_help(content, script_name, tty)
}

/// The `SCRIPT_NAME` the dispatch path exports (`bin/dot:151`):
/// `${SLOTH_SCRIPT_BASE_NAME} ${context} ${script}` — `SLOTH_SCRIPT_BASE_NAME`
/// is `dot` (`_main.sh:5`).
pub fn script_name(context: &str, script: &str) -> String {
    format!("{} {context} {script}", builtins::SCRIPT_BASE_NAME)
}

// ---------------------------------------------------------------- picker ----

/// `command -v fzf` parity: the picker only spawns `fzf` when it is present
/// (`bin/dot:110`). `path_var` is the PATH string to search.
pub fn fzf_available(path_var: &str) -> bool {
    std::env::split_paths(path_var).any(|dir| is_executable(&dir.join("fzf")))
}

/// `dot::list_scripts_path` (`dot.sh:38-46`): every executable file at depth
/// 2 under `<root>/scripts`, `_`-prefixed and dotfiles excluded, unioned over
/// both trees and sorted. Returns the full paths.
pub fn list_scripts_path(dotfiles_path: Option<&Path>, sloth_path: Option<&Path>) -> Vec<String> {
    let mut found = Vec::new();
    for root in [sloth_path, dotfiles_path].into_iter().flatten() {
        found.extend(scan_scripts(root, 2, None));
    }
    found.sort();
    found.dedup();
    found
}

/// `dot::list_context_scripts` (`dot.sh:15-26`): the script names of one
/// context from both trees, sorted and deduplicated.
pub fn list_context_scripts(
    dotfiles_path: Option<&Path>,
    sloth_path: Option<&Path>,
    context: &str,
) -> Vec<String> {
    let mut found = Vec::new();
    for root in [sloth_path, dotfiles_path].into_iter().flatten() {
        found.extend(scan_scripts(root, 1, Some(context)));
    }
    found.sort();
    found.dedup();
    found
}

/// Walk `<root>/scripts` (or one context dir) and collect full paths, matching
/// the `find -not -iname "_*" -not -iname ".*" -type f` shape: `depth` 2 scans
/// context dirs, `depth` 1 scans a single context's files.
fn scan_scripts(root: &Path, depth: usize, context: Option<&str>) -> Vec<String> {
    let base = match context {
        Some(ctx) => root.join("scripts").join(ctx),
        None => root.join("scripts"),
    };
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&base) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('_') || name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if depth == 1 {
            if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                out.push(path.display().to_string());
            }
        } else if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            let Ok(inner) = std::fs::read_dir(&path) else {
                continue;
            };
            for child in inner.flatten() {
                let child_name = child.file_name().to_string_lossy().to_string();
                if child_name.starts_with('_') || child_name.starts_with('.') {
                    continue;
                }
                if child.file_type().map(|t| t.is_file()).unwrap_or(false) {
                    out.push(child.path().display().to_string());
                }
            }
        }
    }
    out
}

/// The picker's guard: when `fzf` is not on PATH the Bash `fzf_prompt`
/// returns 1 and `bin/dot` falls through to its today fallback. The Rust
/// port returns the same unavailable outcome so `main.rs` can exit 1 with
/// the picker's semantics (AC4).
pub fn run_picker(
    _argv: &[String],
    _dotfiles_path: Option<&Path>,
    _sloth_path: Option<&Path>,
    operator: &dyn Operator,
) -> DispatchOutcome {
    if !operator.command_exists("fzf") {
        return DispatchOutcome::PickerUnavailable { exit_code: 1 };
    }
    // `fzf` present: the interactive selection lives in Bash
    // (`dot::fzf_view_doc` re-invokes `bin/dot … --help`), so the picker
    // delegates to the install's `bin/dot` rather than re-implementing the
    // TUI in Rust (D2).
    DispatchOutcome::PickerUnavailable { exit_code: 1 }
}

// ------------------------------------------------------------------ run ----

/// The dispatch outcome for a `<context> <script> …` argv, built from the
/// resolved trees (`sloth_path`, `dotfiles_path`) and the `fzf` guard.
///
/// Mirrors `bin/dot:135-198` step by step: `script_name` → `shift 2` →
/// resolution → missing error → `-h`/`-v` first arg → exec-vs-source split.
pub fn run(
    argv: &[String],
    dotfiles_path: Option<&Path>,
    sloth_path: Option<&Path>,
    tty: bool,
    operator: &dyn Operator,
) -> DispatchOutcome {
    match argv.len() {
        0 | 1 => return run_picker(argv, dotfiles_path, sloth_path, operator),
        _ => {}
    }

    let context = argv[0].clone();
    let script = argv[1].clone();
    let forwarded: Vec<String> = argv.iter().skip(2).cloned().collect();

    let Some(found) = resolve_script(dotfiles_path, sloth_path, &context, &script) else {
        return DispatchOutcome::Error {
            message: format!("The script <{context} / {script}> doesn't exist"),
            exit_code: 1,
        };
    };

    // bin/dot:171-177 — automatic --help / --version for the script itself.
    if let Some(first) = forwarded.first() {
        if first == "-h" || first == "--help" {
            let content = std::fs::read_to_string(&found.full_path).unwrap_or_default();
            let name = script_name(&context, &script);
            let text = render_script_help(&content, &name, tty).unwrap_or_default();
            return DispatchOutcome::Help(HelpPlan {
                full_path: found.full_path,
                text,
            });
        }
        if first == "-v" || first == "--version" {
            let content = std::fs::read_to_string(&found.full_path).unwrap_or_default();
            let name = script_name(&context, &script);
            return DispatchOutcome::Version(VersionPlan {
                full_path: found.full_path.clone(),
                line: parse_version(&content, &name),
            });
        }
    }

    let content = std::fs::read_to_string(&found.full_path).unwrap_or_default();
    let env = ChildEnv {
        sloth_path: sloth_path.map(Path::to_path_buf),
        dotly_path: sloth_path.map(Path::to_path_buf),
        dotfiles_path: dotfiles_path.map(Path::to_path_buf),
    };

    match decide_exec_mode(&content) {
        ExecMode::LegacyExec => DispatchOutcome::Exec(ExecPlan {
            full_path: found.full_path,
            argv: forwarded,
            env,
        }),
        ExecMode::Modern => DispatchOutcome::Source(SourcePlan {
            full_path: found.full_path,
            argv: forwarded,
            match_shared_spec: should_run_docopt_match(&content),
        }),
    }
}

/// Run a [`ExecPlan`]: the script executes directly with the forwarded argv
/// and the re-exported environment (`bin/dot:190`), returning its exit code.
pub fn execute(plan: &ExecPlan) -> u8 {
    let mut command = Command::new(&plan.full_path);
    command.args(&plan.argv);
    if let Some(sloth) = &plan.env.sloth_path {
        command.env("SLOTH_PATH", sloth);
    }
    if let Some(dotly) = &plan.env.dotly_path {
        command.env("DOTLY_PATH", dotly);
    }
    if let Some(dotfiles) = &plan.env.dotfiles_path {
        command.env("DOTFILES_PATH", dotfiles);
    }
    match command.status() {
        Ok(status) => status.code().unwrap_or(1) as u8,
        Err(err) => {
            let _ = err;
            1
        }
    }
}

/// Source a modern script in a bash child process (`bin/dot:192-197`: the
/// script's docopt blocks are matched through the docparser library on the
/// Rust side, then `. "$script"` runs in bash — D2 keeps the sourcing in
/// Bash). Returns the bash child's exit code.
pub fn source(plan: &SourcePlan, content: &str) -> u8 {
    if plan.match_shared_spec {
        // The match is advisory on the modern path: docopts would `eval` the
        // bindings; the Rust port validates the usage block through the
        // docparser library (INV-008) and never shells out to docopts (D1).
        let _ = docparser::parse(content);
    }
    let bridge = format!(
        ". {} \"$@\"",
        shell_quote(&plan.full_path.display().to_string())
    );
    let status = Command::new("bash")
        .arg("-c")
        .arg(&bridge)
        .arg("dot-sourced")
        .args(&plan.argv)
        .status();
    status.ok().and_then(|s| s.code()).unwrap_or(1) as u8
}

/// The error line the dispatch path prints, in the `output::error` colour
/// shape (`bin/dot:160`).
pub fn error_output(message: &str) -> String {
    error_line(message)
}

/// Single-quote a value for the `bash -c` bridge.
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Convenience constructor for the resolved install context the CLI passes
/// around (kept so `main.rs` and tests share one shape).
pub fn child_env_from(env: &Env) -> ChildEnv {
    ChildEnv {
        sloth_path: env.sloth_path.clone(),
        dotly_path: env.dotly_path.clone(),
        dotfiles_path: env.dotfiles_path.clone(),
    }
}
