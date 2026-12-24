//! `sloth pbcopy` / `sloth pbpaste` — the native clipboard passthrough
//! (P3, AC5, INV-011).
//!
//! Selection parity with `bin/pbcopy` / `bin/pbpaste`:
//!
//! 1. `xclip` on `PATH` → `xclip -selection clipboard` (plus `-o` for paste);
//! 2. else the platform clipboard tool (`pbcopy` / `pbpaste`) on `PATH`;
//! 3. else the unsupported message `Unsupported feature` and exit 0 (the
//!    Bash scripts `echo` and exit 0 — parity keeps that exact behavior).
//!
//! "Which tool answers" is decision logic this module owns; running it is the
//! spawn in `main.rs`. No shell is consulted.

use std::path::{Path, PathBuf};

/// Which clipboard direction is being served.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardOp {
    Copy,
    Paste,
}

impl ClipboardOp {
    /// The platform tool name the Bash script probes with `command -vp`
    /// (`bin/pbcopy`, `bin/pbpaste`).
    pub fn platform_tool(self) -> &'static str {
        match self {
            ClipboardOp::Copy => "pbcopy",
            ClipboardOp::Paste => "pbpaste",
        }
    }
}

/// What the clipboard op decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardOutcome {
    /// Spawn `program` with `args` and forward the child's exit code.
    Run { program: PathBuf, args: Vec<String> },
    /// Print the message on stdout and exit 0 (the Bash `echo` branch).
    Unsupported { message: String },
}

/// The `Unsupported feature` line `bin/{pbcopy,pbpaste}` echo.
pub const UNSUPPORTED_MESSAGE: &str = "Unsupported feature";

/// Decide the clipboard op against `path_var` (`PATH`).
///
/// `self_dir` is the directory the invoking entrypoint lives in: the Bash
/// scripts invoked `xclip`/`pbcopy` through `PATH` and `command -vp` (which
/// searches the standard path), so no self-exclusion applies here — the
/// parameter stays for signature symmetry with the launcher.
pub fn plan(op: ClipboardOp, path_var: Option<&Path>, self_dir: &Path) -> ClipboardOutcome {
    let _ = self_dir;
    let path_var = path_var.unwrap_or(Path::new(""));

    if let Some(xclip) = find_in_path("xclip", path_var) {
        let mut args = vec!["-selection".to_string(), "clipboard".to_string()];
        if op == ClipboardOp::Paste {
            args.push("-o".to_string());
        }
        return ClipboardOutcome::Run {
            program: xclip,
            args,
        };
    }

    let tool = op.platform_tool();
    if let Some(platform) = find_in_path(tool, path_var) {
        return ClipboardOutcome::Run {
            program: platform,
            args: Vec::new(),
        };
    }

    ClipboardOutcome::Unsupported {
        message: UNSUPPORTED_MESSAGE.to_string(),
    }
}

/// The first executable file named `name` in `path_var`, in `PATH` order.
///
/// `command -v` semantics: the entry is used even when it is a non-executable
/// file? No — `command -v` reports anything that would be executed, and the
/// shell requires the execute bit, so we do too.
pub fn find_in_path(name: &str, path_var: &Path) -> Option<PathBuf> {
    for dir in std::env::split_paths(path_var) {
        let candidate = dir.join(name);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

/// `-x` on a regular file (following symlinks, like the shell).
pub fn is_executable(path: &Path) -> bool {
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
