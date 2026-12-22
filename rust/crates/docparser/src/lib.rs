//! `docparser` — parse docopt-style `##?` usage blocks and match argv.
//!
//! Public surface: [`parse`] (text → [`Usage`]), [`parse_lines`] (already
//! extracted lines → [`Usage`]), and the [`matcher`] namespace.

pub mod matcher;
pub mod model;
pub mod parser;

pub use matcher::{MatchError, MatchResult, MatchStatus};
pub use model::{Element, OptionDef, Pattern, Usage, UsageSpec};
pub use parser::ParseError;

/// Re-export the matcher entry point at the crate root for tests and the CLI.
pub use matcher::match_argv;

/// Extract `##?` block lines from raw script/header text.
///
/// Each returned line keeps everything after the `##? ` prefix (leading
/// space trimmed); lines that are exactly `##?` become empty strings.
pub fn extract_doc_lines(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("##?")?;
            Some(rest.strip_prefix(' ').unwrap_or(rest).to_string())
        })
        .collect()
}

/// Parse a raw `##?` doc block (with prefixes) into a [`Usage`].
pub fn parse(text: &str) -> Result<Usage, ParseError> {
    parse_lines(&extract_doc_lines(text))
}

/// Parse pre-extracted `##?` block lines into a [`Usage`].
pub fn parse_lines(lines: &[String]) -> Result<Usage, ParseError> {
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let spec = parser::parse_block(&refs)?;

    // Description: the first body line of the leading section, before any
    // `X:` section header.
    let mut description = None;
    for line in &refs {
        if line.ends_with(':') && !line.starts_with(' ') {
            break;
        }
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            description = Some(trimmed.to_string());
            break;
        }
    }

    Ok(Usage { spec, description })
}
