//! Grammar types for docopt-style usage blocks.
//!
//! The model mirrors the constructs dotSloth scripts actually carry (see
//! `tests/fixtures/`, copied verbatim from repository scripts): program
//! literals, `<var>` positional arguments, short and long flags, bracketed
//! optional groups `[a | b]`, required groups `(a | b)`, and `...`
//! repetition suffixes.

use serde::Serialize;

/// A complete usage specification: every pattern plus the option table.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageSpec {
    /// Program name asserted by every usage pattern, when consistent.
    pub program: Option<String>,
    pub patterns: Vec<Pattern>,
    pub options: Vec<OptionDef>,
}

/// One usage line: an alternation of element sequences.
#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    /// Alternatives at the top level: each line's full element sequence.
    pub alternatives: Vec<Vec<Element>>,
}

/// One element of a usage pattern.
#[derive(Debug, Clone, PartialEq)]
pub enum Element {
    /// The program token or a literal word (`a...` carries a repeat suffix).
    Program(String),
    /// A positional argument, e.g. `<context>`.
    Positional { name: String, repeat: bool },
    /// A flag: `-h`, `--help` (`-v...` carries a repeat suffix).
    Flag(String),
    /// A group: bracketed (optional) or parenthesized (required).
    Group {
        optional: bool,
        repeat: bool,
        alternatives: Vec<Vec<Element>>,
    },
}

/// One entry of the `##? Options:` section.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OptionDef {
    pub short: Option<String>,
    pub long: Option<String>,
    /// The `<arg>` this option takes, when declared with a value.
    pub arg: Option<String>,
    /// Option stamp (`v1.2.3`), never the shell version.
    #[serde(skip)]
    pub version: Option<String>,
}

/// A parsed usage block, ready for matching.
#[derive(Debug, Clone)]
pub struct Usage {
    pub spec: UsageSpec,
    /// Body line of the leading description section, if present.
    pub description: Option<String>,
}

impl UsageSpec {
    /// Every option name declared in the options table.
    pub fn declared_option_names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for def in &self.options {
            if let Some(s) = &def.short {
                names.push(s.as_str());
            }
            if let Some(l) = &def.long {
                names.push(l.as_str());
            }
        }
        names
    }
}
