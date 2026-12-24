//! `sloth open` — the native launcher passthrough (P3, AC5, INV-011).
//!
//! Selection parity with `bin/open`:
//!
//! 1. an `open` binary on `PATH` that is not this entrypoint (`type -a open`
//!    minus itself — the launcher is the last candidate, never a hop);
//! 2. otherwise the OS branch: linux → WSL `cmd.exe /C start` when
//!    `/proc/version` carries the Microsoft token, else `xdg-open`, else
//!    `gnome-open`, else the red message + exit 4; cygwin → `cygstart` else
//!    red message + exit 4; anything else → the unknown-OS message + exit 1.
//!
//! Decisions live here (pure, unit-testable); the spawn and the exact output
//! bytes are `main.rs`'s job.

use std::path::{Path, PathBuf};

/// The escaped-red error frame `bin/open` writes (`echo -e "\033[0;31m…"`).
pub const RED: &str = "\x1b[0;31m";
pub const RESET: &str = "\x1b[0m";

/// The OS family `bin/open` branches on (`${SLOTH_OS:-$(uname -s)}`,
/// lowercased).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    Cygwin,
    Unknown,
}

impl Os {
    /// Classify a `uname -s` value the way `tr '[:upper:]' '[:lower:]'` +
    /// the Bash `case "$os"` globs do: `linux*` and `*cygwin*`.
    pub fn parse(value: &str) -> Os {
        let lowered = value.to_lowercase();
        if lowered.starts_with("linux") {
            Os::Linux
        } else if lowered.contains("cygwin") {
            Os::Cygwin
        } else {
            Os::Unknown
        }
    }
}

/// What the launcher decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenOutcome {
    /// Spawn `program` with `args` then the forwarded arguments.
    Run { program: PathBuf, args: Vec<String> },
    /// Print `RED` + `message` + `RESET` on stdout and exit `code`.
    Fail { message: String, code: u8 },
}

impl OpenOutcome {
    /// Append the user's arguments and return the final argv of the run.
    pub fn argv(&self, forwarded: &[String]) -> Vec<String> {
        match self {
            OpenOutcome::Run { args, .. } => {
                let mut all = args.clone();
                all.extend(forwarded.iter().cloned());
                all
            }
            OpenOutcome::Fail { .. } => Vec::new(),
        }
    }
}

/// The two `bin/open` failure texts (`echo -e` payloads, no colours).
pub const LINUX_FAIL_MESSAGE: &str = "Not possible to use `open` command in this system";
pub const UNKNOWN_OS_FAIL_MESSAGE: &str =
    "`open` command or any other known alternative does not exists in this system";

/// `/proc/version` carries the WSL kernel marker `Microsoft` (INV-011's WSL
/// branch marker).
pub fn is_wsl(proc_version: &str) -> bool {
    proc_version.to_lowercase().contains("microsoft")
}

/// Decide what `sloth open` does.
///
/// - `os` — the classified `${SLOTH_OS:-$(uname -s)}` family.
/// - `path_var` — the `PATH` the lookup scans.
/// - `self_path` — the running launcher's path (excluded from the candidates
///   so the launcher never re-invokes itself).
/// - `wsl` — whether `/proc/version` carries the Microsoft token.
pub fn plan(os: &str, path_var: Option<&Path>, self_path: &Path, wsl: bool) -> OpenOutcome {
    let path_var = path_var.unwrap_or(Path::new(""));
    let os = Os::parse(os);

    if let Some(candidate) = find_open_binary(path_var, self_path) {
        return OpenOutcome::Run {
            program: candidate,
            args: Vec::new(),
        };
    }

    match os {
        Os::Linux => {
            if wsl && let Some(cmd_exe) = find_in_path("cmd.exe", path_var) {
                return OpenOutcome::Run {
                    program: cmd_exe,
                    args: vec!["/C".to_string(), "start".to_string()],
                };
            }
            if let Some(xdg) = find_in_path("xdg-open", path_var) {
                return OpenOutcome::Run {
                    program: xdg,
                    args: Vec::new(),
                };
            }
            if let Some(gnome) = find_in_path("gnome-open", path_var) {
                return OpenOutcome::Run {
                    program: gnome,
                    args: Vec::new(),
                };
            }
            OpenOutcome::Fail {
                message: LINUX_FAIL_MESSAGE.to_string(),
                code: 4,
            }
        }
        Os::Cygwin => match find_in_path("cygstart", path_var) {
            Some(cygstart) => OpenOutcome::Run {
                program: cygstart,
                args: Vec::new(),
            },
            None => OpenOutcome::Fail {
                message: LINUX_FAIL_MESSAGE.to_string(),
                code: 4,
            },
        },
        Os::Unknown => OpenOutcome::Fail {
            message: UNKNOWN_OS_FAIL_MESSAGE.to_string(),
            code: 1,
        },
    }
}

/// The `type -a open | grep -v "$FULL_SCRIPT_PATH"` candidates: every
/// executable `open` on `PATH` in order, minus the running launcher itself.
fn find_open_binary(path_var: &Path, self_path: &Path) -> Option<PathBuf> {
    let self_resolved = std::fs::canonicalize(self_path).ok();
    for dir in std::env::split_paths(path_var) {
        let candidate = dir.join("open");
        if !is_executable(&candidate) {
            continue;
        }
        if candidate == self_path {
            continue;
        }
        if let Some(resolved) = &self_resolved
            && std::fs::canonicalize(&candidate).ok().as_ref() == Some(resolved)
        {
            continue;
        }
        return Some(candidate);
    }
    None
}

/// The first executable file named `name` in `PATH` order.
pub fn find_in_path(name: &str, path_var: &Path) -> Option<PathBuf> {
    std::env::split_paths(path_var)
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}

/// `-x` on a regular file (following symlinks, like the shell's `[[ -x ]]`).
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
