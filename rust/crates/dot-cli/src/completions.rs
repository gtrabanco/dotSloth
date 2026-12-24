//! `dot completions --shell <preset>` — clap-generated completion scripts
//! (S3, D5).
//!
//! The generator uses the `clap_complete` crate over a real clap `Command`
//! definition of the `dot` CLI surface, so the emitted script matches what
//! clap itself reports (`dot --help`, subcommand names, flag spellings) and
//! never drifts from the binary it completes. The shipped completion scripts
//! (`shell/{bash,zsh}/completions/_dot`) stay in place (D5): this subcommand
//! is the native path a user installs by hand, not a replacement.
//!
//! Supported presets: `bash`, `zsh`, `fish`, `powershell`, `elvish` — the
//! five shells `clap_complete::Shell` implements. Anything else is a usable
//! clap error (exit 2) naming the valid values.

use std::io::Write;
use std::str::FromStr;

use clap::{Arg, ArgAction, Command};
use clap_complete::Shell;

/// The shell presets `dot completions --shell` accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Bash,
    Zsh,
    Fish,
    Powershell,
    Elvish,
}

impl Preset {
    /// Every accepted spelling, in the order `--help` lists them.
    pub const VALUES: [&'static str; 5] = ["bash", "zsh", "fish", "powershell", "elvish"];

    /// Parse one preset spelling (clap's `--shell` value).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "bash" => Some(Preset::Bash),
            "zsh" => Some(Preset::Zsh),
            "fish" => Some(Preset::Fish),
            "powershell" => Some(Preset::Powershell),
            "elvish" => Some(Preset::Elvish),
            _ => None,
        }
    }

    /// The `clap_complete` generator for this preset.
    pub fn shell(self) -> Shell {
        match self {
            Preset::Bash => Shell::Bash,
            Preset::Zsh => Shell::Zsh,
            Preset::Fish => Shell::Fish,
            Preset::Powershell => Shell::PowerShell,
            Preset::Elvish => Shell::Elvish,
        }
    }

    /// The canonical lowercase name of this preset.
    pub fn name(self) -> &'static str {
        match self {
            Preset::Bash => "bash",
            Preset::Zsh => "zsh",
            Preset::Fish => "fish",
            Preset::Powershell => "powershell",
            Preset::Elvish => "elvish",
        }
    }
}

impl FromStr for Preset {
    type Err = String;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Preset::parse(raw).ok_or_else(|| {
            format!(
                "invalid shell preset `{raw}`: expected one of {}",
                Preset::VALUES.join(", ")
            )
        })
    }
}

/// The `dot` command surface that completions are generated for. Only the
/// names matter for a completion script: the built-ins, the `completions`
/// subcommand and its `--shell` value. Keeping the definition here (rather
/// than parsing argv with it) means generation never changes how `dot` itself
/// classifies an argv — that stays `builtins::classify`'s job (P2/P3).
pub fn command() -> Command {
    Command::new("dot")
        .about("Execute lazy scripts in your dotfiles")
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .action(ArgAction::SetTrue)
                .help("Gives help to the user."),
        )
        .arg(
            Arg::new("version")
                .short('v')
                .long("version")
                .action(ArgAction::SetTrue)
                .help("Show the .Sloth version."),
        )
        .arg(
            Arg::new("latest")
                .short('l')
                .long("latest")
                .action(ArgAction::SetTrue)
                .help("Show the latest .Sloth version available from .Sloth releases"),
        )
        .arg(
            Arg::new("prefix")
                .long("prefix")
                .action(ArgAction::SetTrue)
                .help("Prints the path to .Sloth."),
        )
        .subcommand(
            Command::new("completions")
                .about("Generate a shell completion script")
                .arg(
                    Arg::new("shell")
                        .long("shell")
                        .value_name("SHELL")
                        .required(true)
                        .value_parser(clap::builder::ValueParser::from(
                            <Preset as FromStr>::from_str,
                        ))
                        .help("Shell preset to generate completions for"),
                ),
        )
        .subcommand(Command::new("self-update").about("Autoupdate .Sloth."))
        .subcommand(Command::new("update").about("Same as self-update."))
        .subcommand(Command::new("async-update").about("Same as self-update but asynchronously."))
        .subcommand(Command::new("shellenv").about("Print the loader shellenv for .Sloth."))
}

/// Render the completion script for `preset` into a string. `bin_name` is the
/// command name the script completes (`dot`).
pub fn script(preset: Preset, bin_name: &str) -> String {
    let mut cmd = command();
    let mut out: Vec<u8> = Vec::new();
    clap_complete::generate(preset.shell(), &mut cmd, bin_name, &mut out);
    String::from_utf8_lossy(&out).into_owned()
}

/// Parse a `dot completions …` argv and return the preset.
///
/// Returns `None` for any argv that is not the `completions` subcommand.
/// A `completions` argv that fails clap's parse (missing `--shell`, unknown
/// value) prints clap's diagnostic and exits 2, the misuse code.
pub fn parse_completions(argv: &[String]) -> Option<Result<Preset, i32>> {
    if argv.first().map(String::as_str) != Some("completions") {
        return None;
    }
    let args: Vec<&str> = std::iter::once("dot")
        .chain(argv.iter().map(String::as_str))
        .collect();
    let matches = match command().try_get_matches_from(args) {
        Ok(matches) => matches,
        Err(err) => {
            let _ = err.print();
            return Some(Err(u8::try_from(err.exit_code()).unwrap_or(2) as i32));
        }
    };
    let preset = matches
        .subcommand_matches("completions")
        .and_then(|sub| sub.get_one::<Preset>("shell").copied());
    Some(match preset {
        Some(preset) => Ok(preset),
        None => Err(2),
    })
}

/// Write the completion script for `preset` to `stdout`.
pub fn emit(preset: Preset, stdout: &mut dyn Write) -> std::io::Result<()> {
    let text = script(preset, "dot");
    stdout.write_all(text.as_bytes())
}
