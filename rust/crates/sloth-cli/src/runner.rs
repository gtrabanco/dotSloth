//! The script runner — `sloth sloth <script> [args…]` (P2, D7, AC4).
//!
//! `bin/sloth`'s body is the legacy runner: it takes a script path, renders
//! its `-h`/`-v` through `docs::parse` (which shells to `docopts`), execs
//! `bin/dot` when the script is not executable, and otherwise runs the
//! docs::parse-gated source path. D7 splits the four native paths off into
//! the binary while keeping the legacy source path delegated so it stays
//! byte-identical:
//!
//! - no args → exit 0;
//! - `-h`/`--help` → the script's `##?` block rendered through the
//!   `docparser` library (the unit-02 pattern, never `docopts`);
//! - `-v`/`--version` → the script's version line;
//! - non-executable (or missing) script path → `bin/dot` with argv equal to
//!   the `bin/sloth:24-32` delegation;
//! - executable script → `bin/sloth` with `DOT_SLOTH_LEGACY=true` so its
//!   legacy docs::parse-gated source path serves.
//!
//! `sloth sloth` renders help the way `docs::parse_docopt` does, minus the
//! ANSI painting when stdout is not a TTY (`builtins::render_help`).

use std::path::{Path, PathBuf};

/// The legacy-flag env var the delegate reads: `DOT_SLOTH_LEGACY=true` forces
/// `bin/sloth`'s legacy body (the unit-02 `DOT_DOT_CLI_LEGACY` pattern, D7).
pub const LEGACY_FLAG: &str = "DOT_SLOTH_LEGACY";

/// What the runner decided for the given argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunnerOutcome {
    /// Print `text` on stdout and exit with `exit_code`.
    Print { text: String, exit_code: u8 },
    /// Exit with `exit_code` without touching a binary (the no-args path).
    Exit(u8),
    /// Spawn `program` with `args` and the delegated environment.
    Delegate {
        program: PathBuf,
        args: Vec<String>,
        env: DelegateEnv,
    },
}

/// The environment a delegated runner child receives.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DelegateEnv {
    pub sloth_path: Option<PathBuf>,
    pub dotly_path: Option<PathBuf>,
    pub dotfiles_path: Option<PathBuf>,
    /// `Some(true)` sets `DOT_SLOTH_LEGACY=true` (D7's executable-script
    /// delegation).
    pub legacy: Option<bool>,
}

/// Decide what `sloth sloth <argv…>` does, given the resolved install root.
///
/// `argv` is the subcommand's argv (program name already stripped), so
/// `argv[0]` is the script path and `argv[1..]` the forwarded args.
pub fn run(argv: &[String], root: &Path) -> RunnerOutcome {
    let Some(script) = argv.first() else {
        return RunnerOutcome::Exit(0);
    };
    let forwarded: Vec<String> = argv.iter().skip(1).cloned().collect();

    if forwarded.first().map(String::as_str) == Some("-h")
        || forwarded.first().map(String::as_str) == Some("--help")
    {
        return print_help(script);
    }
    if forwarded.first().map(String::as_str) == Some("-v")
        || forwarded.first().map(String::as_str) == Some("--version")
    {
        return print_version(script);
    }

    if !is_executable(Path::new(script)) {
        return delegate_bin_dot(argv, root);
    }

    delegate_legacy(script, &forwarded, root)
}

/// `bin/sloth:24-32` — the non-executable script path hands the whole argv
/// to the install's own `bin/dot` (`"$@"`, args equal).
fn delegate_bin_dot(argv: &[String], root: &Path) -> RunnerOutcome {
    RunnerOutcome::Delegate {
        program: root.join("bin/dot"),
        args: argv.to_vec(),
        env: DelegateEnv::default(),
    }
}

/// The executable-script path stays Bash (D7): `bin/sloth` runs its legacy
/// docs::parse-gated source path with the forwarded args.
fn delegate_legacy(script: &str, forwarded: &[String], root: &Path) -> RunnerOutcome {
    let mut args = Vec::with_capacity(forwarded.len() + 1);
    args.push(script.to_string());
    args.extend(forwarded.iter().cloned());
    RunnerOutcome::Delegate {
        program: root.join("bin/sloth"),
        args,
        env: DelegateEnv {
            legacy: Some(true),
            ..DelegateEnv::default()
        },
    }
}

/// Render the script's `##?` block through the docparser library
/// (`docs::parse_docopt` equivalent; the unit-02 `render_help` renderer).
fn print_help(script: &str) -> RunnerOutcome {
    let content = std::fs::read_to_string(script).unwrap_or_default();
    let name = script_name(script);
    let text = dot_cli::builtins::render_help(&content, &name, false).unwrap_or_default();
    RunnerOutcome::Print { text, exit_code: 0 }
}

/// `docs::parse_version` output for `sloth sloth <script> -v` — bin/sloth's
/// `-v` branch (docs.sh:100-101 calls `docs::parse_version` with
/// `SCRIPT_NAME=$(basename "$1")` already set, bin/sloth:23). Branch order
/// and wording are scripts/core/src/docs.sh:7-31's:
///
/// - SCRIPT_VERSION assignments → the `sort -Vr`-highest value, echoed as
///   `"${SCRIPT_NAME} ${version}"` (docs.sh:26-29);
/// - no assignment → the `#?` header lines echoed line-per-line, no prefix
///   (docs.sh:13-16, the early `echo "$version" && return`);
/// - neither → `"${SCRIPT_NAME} v0.0.0"` (docs.sh:30).
fn print_version(script: &str) -> RunnerOutcome {
    let content = std::fs::read_to_string(script).unwrap_or_default();
    let name = script_name(script);
    let outcome_text = version_text(&content, &name);
    RunnerOutcome::Print {
        text: outcome_text,
        exit_code: 0,
    }
}

/// One `docs::parse_version` branch over the raw script content, ending in a
/// trailing newline (the oracle's `echo`): the highest `SCRIPT_VERSION`
/// assignment with the script-name prefix, else the raw `#?` header lines
/// (no prefix, their own early return), else `<name> v0.0.0`.
pub fn script_version(content: &str) -> String {
    version_text(content, "")
}

/// The `docs::parse_version` branch tree for the given `SCRIPT_NAME` prefix
/// (empty when the caller — `script_version`'s tests and dot-cli's
/// dispatcher-equivalent — renders without one).
fn version_text(content: &str, name: &str) -> String {
    // scripts/core/src/docs.sh:12 — `awk '/SCRIPT_VERSION[=| ]"?(.[^";]*)"?;?$/ {gsub(/[=|"]/, " "); print $NF}'`:
    // an assignment anywhere in the line whose value ends it, separators
    // `[=|"]` collapse away, and awk's `$NF` hands the bare value.
    let declared: Vec<String> = content
        .lines()
        .filter_map(|line| {
            let marker = line.find("SCRIPT_VERSION")?;
            let after = marker + "SCRIPT_VERSION".len();
            if after > line.len() {
                return None;
            }
            let rest = &line[after..];
            let value = rest
                .trim_start_matches(|c: char| c == '=' || c == '|' || c.is_whitespace())
                .trim()
                .trim_matches('"')
                .trim_end_matches(';')
                .trim();
            (!value.is_empty()).then(|| value.to_string())
        })
        .collect();
    if let Some(highest) = declared
        .iter()
        .max_by(|a, b| dot_cli::builtins::version_cmp(a, b))
    {
        if name.is_empty() {
            return format!("{highest}\n");
        }
        return format!("{name} {highest}\n");
    }

    // docs.sh:13-16 — the `#?` headers echo raw, one per line, before any
    // SCRIPT_NAME block runs: no prefix on this branch.
    let header: Vec<String> = content
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("#?")?;
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            Some(rest.trim().to_string())
        })
        .collect();
    if !header.is_empty() {
        let mut text = String::new();
        for line in header {
            text.push_str(&line);
            text.push('\n');
        }
        return text;
    }

    if name.is_empty() {
        "v0.0.0\n".to_string()
    } else {
        format!("{name} v0.0.0\n")
    }
}

/// The `SCRIPT_NAME` bin/sloth exports for the runner surface: line 23 sets
/// `SCRIPT_NAME=$(basename "$1")` unconditionally before `docs::parse`, so
/// the runner's `-v` prefix is always the bare file name — the
/// `${SLOTH_SCRIPT_BASE_NAME} <context> <script>` derivation (docs.sh:24-27)
/// belongs to `bin/dot`'s dispatcher surface, not here.
fn script_name(script: &str) -> String {
    Path::new(script)
        .file_name()
        .map(|file| file.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// `[[ -x path ]]` over a regular file — the `bin/sloth` `-x` gate.
fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}
