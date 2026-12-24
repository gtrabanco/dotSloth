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
    // the pattern only SELECTS lines (a marker anywhere, its value ending
    // the line through optional quote/semicolon — `"?;?$`); the VALUE is
    // awk's `$NF` over the whole line after separators `[=|"]` collapse to
    // spaces — quirks included: `"5.0";` → `;`, `""` → the marker token,
    // `1|2` → `2` (live-probed against mawk 1.3.4, the docs.sh runtime).
    let declared: Vec<String> = content
        .lines()
        .filter_map(assignment_nth_field)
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

    // docs.sh:13-16 — `awk '/^#\?/ {sub(/^#\? ?/, "", $0); print}'`: the
    // strip is `#?` plus AT MOST ONE space — inner indent and trailing
    // whitespace survive. The headers echo line-per-line, before any
    // SCRIPT_NAME block runs: no prefix on this branch.
    let mut text = String::new();
    for line in content.lines() {
        let Some(rest) = line.strip_prefix("#?") else {
            continue;
        };
        text.push_str(rest.strip_prefix(' ').unwrap_or(rest));
        text.push('\n');
    }
    // docs.sh:13 captures the awk output through `$( )`, which strips ALL
    // trailing newlines: bare `#?` lines vanish while they trail (an
    // inner one leaves a blank line), and all-bare headers echo nothing —
    // the branch yields nothing and `v0.0.0` falls through.
    while text.ends_with('\n') {
        text.pop();
    }
    if !text.is_empty() {
        text.push('\n');
        return text;
    }

    if name.is_empty() {
        "v0.0.0\n".to_string()
    } else {
        format!("{name} v0.0.0\n")
    }
}

/// docs.sh:12's awk contract: the line is selected when SOME
/// `SCRIPT_VERSION` occurrence is followed by exactly one `[=| ]` separator
/// and a value that reaches end-of-line through the optional
/// `"?;?$` tail (mawk backtracks the optional quote/semicolon; the value
/// chars between may not contain `"` or `;`, and the first value char may
/// be the `"` of an unclosed/empty assignment). The returned value is awk's
/// `$NF` of the whole line after `gsub(/[=|"]/, " ")` — every token on the
/// line participates, so `x=1 SCRIPT_VERSION="5.0"` gives `5.0` and
/// `SCRIPT_VERSION = "5.0"` never even selects (no separator-adjacent
/// match, the `=` blocks `[^";]*`). `None` when the line is not selected.
fn assignment_nth_field(line: &str) -> Option<String> {
    let mut selected = false;
    for (index, _) in line.match_indices("SCRIPT_VERSION") {
        let Some(sep) = line[index + "SCRIPT_VERSION".len()..].chars().next() else {
            continue;
        };
        if !matches!(sep, '=' | '|' | ' ') {
            continue;
        }
        let tail = &line[index + "SCRIPT_VERSION".len() + sep.len_utf8()..];
        if tail_value_ok(tail) {
            selected = true;
            break;
        }
    }
    if !selected {
        return None;
    }
    let gsubbed: String = line
        .chars()
        .map(|c| if matches!(c, '=' | '|' | '"') { ' ' } else { c })
        .collect();
    gsubbed.split_whitespace().next_back().map(str::to_string)
}

/// The `"?;?$` end anchor, matched with the pattern's exact grammar over
/// the tail after the separator: one optional leading `"`, one arbitrary
/// char (the `.` of `(.[^";]*)`), then a prefix of what remains free of
/// `"`/`;`, closed by the `"?;?` suffix (ε, `"`, `;`, or `";`) at the
/// end-of-line. Live-probed tails: `"` ✓, `""` ✓, `5.0"` ✓, `"5.0` ✓,
/// `"a"` ✓, `;` ✓, `x;` ✓, `a""` ✗, `a;b"` ✗, `a"b` ✗.
fn tail_value_ok(tail: &str) -> bool {
    let mut starts = [tail, tail];
    if let Some(stripped) = tail.strip_prefix('"') {
        starts[1] = stripped;
    }
    for start in starts {
        let Some(dot) = start.chars().next() else {
            continue; // `(.[^";]*)` needs one value char
        };
        let rest = &start[dot.len_utf8()..];
        for suffix in ["\";", ";", "\"", ""] {
            if let Some(middle) = rest.strip_suffix(suffix)
                && !middle.contains(['"', ';'])
            {
                return true;
            }
        }
    }
    false
}

/// Test/example hook: `version_text` over a caller-provided `SCRIPT_NAME`
/// prefix (the example probe and the battery's oracle parity use it; the
/// runner itself derives the prefix from the script path).
#[doc(hidden)]
pub fn version_text_public(content: &str, name: &str) -> String {
    version_text(content, name)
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
