//! Usage-block text → [`UsageSpec`] parser.
//!
//! Accepts exactly the constructs dotSloth scripts carry (fixtures verbatim
//! in the crate's tests): literal tokens, `<var>` positionals, short and long
//! flags, `|`-separated element-level or group-level alternations, bracketed
//! optional groups, parenthesized required groups, and `...` repeat suffixes
//! on positionals and single-token bracket groups.

use crate::model::{Element, OptionDef, Pattern, UsageSpec};

/// What stopped a parse, in the granularity the unit promised: unhandled
/// constructs surface as errors, never as a wrong match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// No usage pattern could be extracted from the block.
    NoUsagePatterns,
    /// A usage pattern asserts no program token (not even `a/b`).
    NoProgramToken,
    /// Usage patterns assert different program tokens (degenerate block).
    ProgramMismatch { program: String, other: String },
    /// A token the fixture grammar does not cover (syntax, not semantics).
    UnhandledConstruct { line: String, token: String },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::NoUsagePatterns => write!(f, "no usage patterns found in block"),
            ParseError::NoProgramToken => write!(f, "usage pattern without a program token"),
            ParseError::ProgramMismatch { program, other } => {
                write!(f, "conflicting program tokens {program:?} and {other:?}")
            }
            ParseError::UnhandledConstruct { line, token } => {
                write!(f, "unhandled construct {token:?} in usage line {line:?}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse a full `##?` doc block into a [`UsageSpec`].
///
/// `lines` are the block's lines without the `##?` prefixes (as
/// `docparser::extract_doc_lines` produces them).
pub fn parse_block(lines: &[&str]) -> Result<UsageSpec, ParseError> {
    let mut section: Option<&str> = None;
    let mut patterns: Vec<Pattern> = Vec::new();
    let mut options: Vec<OptionDef> = Vec::new();

    for line in lines {
        match *line {
            "Usage:" => {
                section = Some("Usage:");
                continue;
            }
            "Arguments:" | "Options:" | "Examples:" => {
                section = Some(line);
                continue;
            }
            _ => {}
        }

        // Blank and unindented prose lines only end the Usage section.
        if !line.starts_with(' ') && !line.starts_with('\t') {
            section = None;
            continue;
        }

        match section {
            Some("Usage:") => {
                if let Some(spec_line) = parse_usage_line(line)? {
                    patterns.push(spec_line);
                }
            }
            Some("Options:") => {
                if let Some(def) = parse_option_line(line) {
                    options.push(def);
                }
            }
            _ => {}
        }
    }

    if patterns.is_empty() {
        return Err(ParseError::NoUsagePatterns);
    }

    // Enrich option definitions with args discovered by usage-line
    // adjacency (`--pkgmgr <pm>` in usage; the table line lacks `<arg>`).
    for def in &mut options {
        if def.arg.is_some() {
            continue;
        }
        let spellings = [&def.short, &def.long].into_iter().flatten();
        for spelling in spellings {
            if let Some(arg) = adjacency_arg_in_patterns(&patterns, spelling) {
                def.arg = Some(arg);
                break;
            }
        }
    }

    // Every pattern must assert the same program token; a degenerate block
    // (missing or conflicting programs) is rejected, never matched.
    let mut program: Option<String> = None;
    for pattern in &patterns {
        let first = pattern.alternatives.first().and_then(|seq| seq.first());
        match first {
            Some(Element::Program(p)) => match &program {
                Some(prev) if prev != p => {
                    return Err(ParseError::ProgramMismatch {
                        program: prev.clone(),
                        other: p.clone(),
                    });
                }
                Some(_) => {}
                None => program = Some(p.clone()),
            },
            _ => return Err(ParseError::NoProgramToken),
        }
    }
    let program = program.take().unwrap_or_default();

    Ok(UsageSpec {
        program: Some(program),
        patterns,
        options,
    })
}

/// The positional name `flag` feeds on any usage line (`--pkgmgr <pm>`).
fn adjacency_arg_in_patterns(patterns: &[Pattern], flag: &str) -> Option<String> {
    fn walk(seq: &[Element], spelling: &str) -> Option<String> {
        for window in seq.windows(2) {
            if let (Element::Flag(f), Element::Positional { name, .. }) = (&window[0], &window[1])
                && f == spelling
            {
                return Some(name.clone());
            }
        }
        for el in seq {
            if let Element::Group { alternatives, .. } = el {
                for alt in alternatives {
                    if let Some(found) = walk(alt, spelling) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }
    for pattern in patterns {
        for seq in &pattern.alternatives {
            if let Some(found) = walk(seq, flag) {
                return Some(found);
            }
        }
    }
    None
}

/// Parse one `Usage:` line into a [`Pattern`].
///
/// Alternations inside a line: token-level (`-h | --help`) and group-level
/// (`[[ -n | --names] | [-p | --patch]]`-style). Bare lines with no tokens
/// are skipped.
fn parse_usage_line(line: &str) -> Result<Option<Pattern>, ParseError> {
    let trimmed = line.trim();

    let top_alts = split_top_level(trimmed, '|');
    let mut alternatives = Vec::with_capacity(top_alts.len());

    for alt in top_alts {
        let elements = parse_element_sequence(alt, line)?;
        if elements.is_empty() {
            continue;
        }
        alternatives.push(elements);
    }

    if alternatives.is_empty() {
        return Ok(None);
    }

    Ok(Some(Pattern { alternatives }))
}

/// Parse a whitespace-separated element sequence, flattening flag-only
/// multi-alternative groups (`[-h | --help]` → flags `-h`, `--help`).
fn parse_element_sequence(text: &str, full_line: &str) -> Result<Vec<Element>, ParseError> {
    let mut elements = Vec::new();
    let mut rest = text;

    while !rest.is_empty() {
        let rest_trimmed = rest.trim_start();
        if rest_trimmed.is_empty() {
            break;
        }
        rest = rest_trimmed;

        if let Some(stripped) = rest.strip_prefix('[') {
            let (group, tail) = take_group(stripped, '[', ']', full_line)?;
            let inner = group.trim();
            let repeated = inner.ends_with("...");
            let core = if repeated {
                inner.trim_end_matches('.').trim_end()
            } else {
                inner
            };
            let alternatives = parse_group_alternatives(core, full_line)?;

            if repeated {
                // [<x>...] / [-f...]: a single repeatable element.
                push_repeated(&mut elements, &alternatives, inner, full_line)?;
                rest = tail;
                continue;
            }

            // `[-v]...`: the ellipsis after the group repeats it. Only
            // single-flag branches are in the fixture grammar; anything else
            // is an unhandled construct, not a silent repeat.
            let (repeat, rest_after) = take_group_repeat(tail, &alternatives, full_line)?;
            elements.push(Element::Group {
                optional: true,
                repeat,
                alternatives,
            });
            rest = rest_after;
            continue;
        }

        if let Some(stripped) = rest.strip_prefix('(') {
            let (group, tail) = take_group(stripped, '(', ')', full_line)?;
            let inner = group.trim();
            let alternatives = parse_group_alternatives(inner, full_line)?;

            // `(-v | -q)...`: repeating required group, same restriction as
            // the bracket form.
            let (repeat, rest_after) = take_group_repeat(tail, &alternatives, full_line)?;
            elements.push(Element::Group {
                optional: false,
                repeat,
                alternatives,
            });
            rest = rest_after;
            continue;
        }

        // Plain token up to the next space or group opener.
        let end = rest.find([' ', '[', '(']).unwrap_or(rest.len());
        let (token, tail) = rest.split_at(end);
        let token = token.trim();
        if !token.is_empty() {
            append_plain(&mut elements, token, full_line)?;
        }
        rest = tail;
    }

    Ok(elements)
}

/// Append a repeatable element from a `[<x>...]` / `[-f...]` group.
fn push_repeated(
    elements: &mut Vec<Element>,
    alternatives: &[Vec<Element>],
    inner: &str,
    _full_line: &str,
) -> Result<(), ParseError> {
    let unhandled = || ParseError::UnhandledConstruct {
        line: inner.to_string(),
        token: inner.to_string(),
    };
    if alternatives.len() != 1 || alternatives[0].len() != 1 {
        return Err(unhandled());
    }
    match alternatives[0][0].clone() {
        Element::Positional { name, .. } => {
            elements.push(Element::Positional { name, repeat: true });
            Ok(())
        }
        Element::Flag(flag) => {
            // [-f...]: the flag element carries the suffix.
            elements.push(Element::Flag(format!("{flag}...")));
            Ok(())
        }
        _ => Err(unhandled()),
    }
}

/// Alternatives inside a group's inner text.
fn parse_group_alternatives(inner: &str, full_line: &str) -> Result<Vec<Vec<Element>>, ParseError> {
    let mut alternatives = Vec::new();
    for alt in split_top_level(inner, '|') {
        let elements = parse_element_sequence(alt, full_line)?;
        if !elements.is_empty() {
            alternatives.push(elements);
        }
    }
    if alternatives.is_empty() {
        return Err(ParseError::UnhandledConstruct {
            line: full_line.to_string(),
            token: inner.to_string(),
        });
    }
    Ok(alternatives)
}

/// `<all_files>...` at top level: repeatable positional; `-v...` carries the
/// suffix on the flag token.
fn append_plain(
    elements: &mut Vec<Element>,
    token: &str,
    full_line: &str,
) -> Result<(), ParseError> {
    // A bare ellipsis binds to nothing: degenerate, never a literal.
    if token == "..." {
        return Err(ParseError::UnhandledConstruct {
            line: full_line.to_string(),
            token: token.to_string(),
        });
    }
    if let Some(name) = token
        .strip_prefix('<')
        .and_then(|t| t.strip_suffix("..."))
        .and_then(|t| t.strip_suffix('>'))
    {
        elements.push(Element::Positional {
            name: name.to_string(),
            repeat: true,
        });
        return Ok(());
    }
    if let Some(name) = token.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {
        elements.push(Element::Positional {
            name: name.to_string(),
            repeat: false,
        });
        return Ok(());
    }
    if token.starts_with('-') {
        elements.push(Element::Flag(token.to_string()));
        return Ok(());
    }
    if token.ends_with("...") && token.len() > 3 {
        // Literal repeat token (`a...`): encoded on the word itself.
        let base = token.trim_end_matches('.').to_string();
        elements.push(Element::Program(format!("{base}...")));
        return Ok(());
    }
    // Program or literal: `a/b` normalizes to its last component.
    let normalized = token.rsplit('/').next().unwrap_or(token).to_string();
    elements.push(Element::Program(normalized));
    Ok(())
}

/// Consume a balanced `open…close` group from the start of `rest`.
fn take_group<'a>(
    rest: &'a str,
    open: char,
    close: char,
    full_line: &str,
) -> Result<(&'a str, &'a str), ParseError> {
    let mut depth = 1usize;
    for (idx, ch) in rest.char_indices() {
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                return Ok((&rest[..idx], &rest[idx + 1..]));
            }
        }
    }
    Err(ParseError::UnhandledConstruct {
        line: full_line.to_string(),
        token: open.to_string(),
    })
}

/// Detect and consume a `...` repetition suffix after a group's closing
/// bracket. Returns whether the group repeats and the remaining text.
///
/// Only single-flag branches repeat in the fixture grammar (`[-v]...`);
/// anything else is an unhandled construct, never a silent repeat.
fn take_group_repeat<'a>(
    tail: &'a str,
    alternatives: &[Vec<Element>],
    full_line: &str,
) -> Result<(bool, &'a str), ParseError> {
    let trimmed = tail.trim_start();
    if !trimmed.starts_with("...") {
        return Ok((false, tail));
    }
    for alt in alternatives {
        if alt.len() != 1 || !matches!(alt[0], Element::Flag(_)) {
            return Err(ParseError::UnhandledConstruct {
                line: full_line.to_string(),
                token: trimmed.trim_end_matches("...").to_string(),
            });
        }
    }
    Ok((true, &trimmed[3..]))
}

/// Split on `|` at bracket depth 0 (top-level alternation only).
fn split_top_level(text: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (idx, ch) in text.char_indices() {
        match ch {
            '[' | '(' => depth += 1,
            ']' | ')' => depth = depth.saturating_sub(1),
            c if c == sep && depth == 0 => {
                parts.push(&text[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// One `Options:` line. Continuation lines register no new tokens.
fn parse_option_line(line: &str) -> Option<OptionDef> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    let mut short: Option<String> = None;
    let mut long: Option<String> = None;
    let mut arg: Option<String> = None;
    let mut saw_flag = false;

    for token in trimmed.split_whitespace() {
        if token == "..." {
            continue;
        }
        if token.starts_with('<') && token.ends_with('>') {
            arg = Some(token.trim_matches(|c| c == '<' || c == '>').to_string());
        } else if token.starts_with("--") {
            long = Some(token.to_string());
            saw_flag = true;
        } else if token.starts_with('-') {
            short = Some(token.to_string());
            saw_flag = true;
        } else if saw_flag {
            // Descriptive prose after the flags: not a bound argument.
            break;
        }
    }

    if short.is_none() && long.is_none() {
        return None;
    }
    Some(OptionDef {
        short,
        long,
        arg,
        version: None,
    })
}
