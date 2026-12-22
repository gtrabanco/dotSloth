//! Argv matching against a [`UsageSpec`].
//!
//! Deliberate, unit-scoped policy (this contract binds units 02/03):
//! - Flags are a vocabulary: declared in `Options:` or appearing on usage
//!   lines. They are extracted anywhere in argv; pattern flag elements are
//!   satisfied by the extraction, never by positional order.
//! - Multi-spelling flag groups (`[-h | --help]`) are either-or: one seen
//!   spelling satisfies the group; every seen spelling is bound.
//! - A flag carrying `<arg>` (declared, or `<flag> <arg>` adjacency on the
//!   usage line) consumes the next argv word as its value.
//! - Strict adjacency: a valueless flag directly feeding a single positional
//!   slot is a rejected alternative — `--force git` with `--force` valueless
//!   never rebinds `git` as positional (`no_match`, no clap-style rescue).
//! - Alternations fork on word-stream position; the first pattern (source
//!   order) whose positional sequence consumes every positional word wins.
//! - Unknown flags: a `-`-token outside the vocabulary is `UnknownFlag`,
//!   never a silent positional word.

use std::collections::HashMap;

use crate::model::{Element, UsageSpec};

/// Captured values keyed by spelling.
type Bindings = HashMap<String, serde_json::Value>;
/// Memo: (element index, word index) → partial result with next word index.
type Memo = HashMap<(usize, usize), Option<(Bindings, usize)>>;

/// Failure to match argv against the spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchError {
    /// No pattern matched the argv.
    NoMatch,
    /// A `-`-token that is neither a declared option nor a usage-line flag.
    UnknownFlag(String),
}

impl std::fmt::Display for MatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MatchError::NoMatch => write!(f, "no_match"),
            MatchError::UnknownFlag(tokens) => {
                write!(f, "unknown flag: {tokens}")
            }
        }
    }
}

impl std::error::Error for MatchError {}

/// Status of a completed match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchStatus {
    /// Matched with a non-empty binding set.
    Success,
}

/// Successful match outcome.
#[derive(Debug, Clone)]
pub enum MatchResult {
    /// A pattern consumed the whole argv.
    Match {
        /// Pattern index (0-based, source order).
        pattern_index: usize,
        /// Human-readable provenance of the matched line.
        matched: String,
        /// Captured values keyed by spelling: flag spellings (bool or count),
        /// `<var>` and bare `var` for positionals, `<arg>`/`arg` and the
        /// canonical spelling for value flags.
        bindings: HashMap<String, serde_json::Value>,
        status: MatchStatus,
    },
}

/// One option's synthesis across the option table and the usage lines.
#[derive(Debug, Clone)]
struct OptionSyn {
    /// All declared spellings (option table only).
    spellings: Vec<String>,
    /// The declared `<arg>` name, when known.
    arg_name: Option<String>,
}

/// Global option vocabulary: alias sets + value carrying.
struct Vocab {
    /// Spelling → option index in `syn`.
    spelling: HashMap<String, usize>,
    syn: Vec<OptionSyn>,
}

impl Vocab {
    fn index_of(&self, flag: &str) -> Option<usize> {
        self.spelling.get(flag).copied()
    }
}

/// Match argv against the spec.
pub fn match_argv(spec: &UsageSpec, argv: &[String]) -> Result<MatchResult, MatchError> {
    let vocab = build_vocab(spec);

    for (idx, pattern) in spec.patterns.iter().enumerate() {
        for seq in &pattern.alternatives {
            if let Some(result) = try_pattern(spec, seq, argv, &vocab) {
                return Ok(MatchResult::Match {
                    pattern_index: idx,
                    matched: format!("pattern {idx}"),
                    bindings: result,
                    status: MatchStatus::Success,
                });
            }
        }
    }

    // Triage: any argv flag outside the whole vocabulary is an unknown flag;
    // vocabulary words that merely matched no pattern are no_match.
    for arg in argv {
        if flag_like(arg) && vocab.index_of(arg).is_none() && !flag_in_any_line(spec, arg) {
            return Err(MatchError::UnknownFlag(arg.clone()));
        }
    }
    Err(MatchError::NoMatch)
}

/// Try one pattern alternative against argv on the word stream.
fn try_pattern(
    spec: &UsageSpec,
    seq: &[Element],
    argv: &[String],
    vocab: &Vocab,
) -> Option<HashMap<String, serde_json::Value>> {
    // 1. Classify argv tokens for this pattern's flag set.
    let flag_set = collect_pattern_flags(seq);
    // 2. Extract flags with values, walking argv with value consumption.
    let mut words: Vec<String> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut values: HashMap<String, String> = HashMap::new();

    let mut i = 0;
    while i < argv.len() {
        let token = &argv[i];
        if !flag_like(token) {
            words.push(token.clone());
            i += 1;
            continue;
        }
        // The option this token belongs to: usage-line flag or declared
        // option (table forgiveness — -h works on lines that list only
        // --help). Group alternatives are covered by the flag_set union.
        let owner = option_owner(spec, vocab, &flag_set, token);
        let arg_name = value_flag_arg(spec, vocab, token);

        let Some(owner) = owner else {
            // Unknown for this vocabulary: the pattern cannot match.
            return None;
        };

        if let Some(arg) = arg_name {
            let value = argv.get(i + 1).filter(|v| !flag_like(v))?.clone();
            values.insert(owner.clone(), value.clone());
            values.insert(format!("<{arg}>"), value.clone());
            values.insert(arg, value);
            *seen.entry(owner).or_insert(0) += 1;
            i += 2;
        } else {
            // Strict adjacency: valueless flag feeding a single positional.
            if argv
                .get(i + 1)
                .is_some_and(|next| !flag_like(next) && flag_feeds_single_positional(seq, token))
            {
                return None;
            }
            *seen.entry(owner).or_insert(0) += 1;
            i += 1;
        }
    }

    // 3. Match the positional/program skeleton on the word stream.
    let mut memo: Memo = HashMap::new();
    let (bindings, next) = seq_match(spec, seq, 0, &words, 0, &seen, vocab, &mut memo)?;
    if next != words.len() {
        return None;
    }

    // 4. Bind flags: canonical spelling + alias spellings; counts for repeats.
    let mut all = bindings;
    for (flag, count) in seen {
        let value = if count > 1 {
            serde_json::json!(count)
        } else {
            serde_json::json!(true)
        };
        all.insert(flag.clone(), value.clone());
        // Alias spellings from the vocabulary.
        if let Some(vi) = vocab.index_of(&flag) {
            for alias in &vocab.syn[vi].spellings {
                all.entry(alias.clone()).or_insert_with(|| value.clone());
            }
        }
    }
    for (canonical, value) in values {
        all.insert(canonical, serde_json::json!(value));
    }
    Some(all)
}

/// Flag vocabulary summary for one alternative.
fn collect_pattern_flags(seq: &[Element]) -> Vec<String> {
    fn walk(seq: &[Element], out: &mut Vec<String>) {
        for el in seq {
            match el {
                Element::Flag(f) => out.push(f.trim_end_matches("...").to_string()),
                Element::Group { alternatives, .. } => {
                    for alt in alternatives {
                        walk(alt, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(seq, &mut out);
    out
}

/// The option identity `token` belongs to: `--pkgmgr` vs `-p` share an id
/// when the option table or a usage-line alternation ties them.
#[allow(clippy::too_many_arguments)]
fn option_owner(
    spec: &UsageSpec,
    vocab: &Vocab,
    flag_set: &[String],
    token: &str,
) -> Option<String> {
    if flag_set.iter().any(|f| f == token) {
        return Some(token.to_string());
    }
    // Option-table forgiveness: a declared option not listed on this
    // pattern's line still consumes its argv slot when it can only be a
    // flag (docopt treats Options as a global vocabulary).
    if let Some(vi) = vocab.index_of(token) {
        let _ = vi;
        return Some(token.to_string());
    }
    // Alternatively the spelling belongs to a known option's alias set.
    if let Some(seen_owner) = spelling_owner(vocab, token) {
        let _ = spec;
        return Some(seen_owner);
    }
    None
}

/// The canonical spelling `token` belongs to via the option table.
fn spelling_owner(vocab: &Vocab, token: &str) -> Option<String> {
    vocab
        .index_of(token)
        .map(|vi| vocab.syn[vi].spellings.clone())
        .and_then(|spellings| {
            spellings
                .iter()
                .find(|s| **s == token || s.starts_with("--"))
                .cloned()
        })
}

/// The `<arg>` name when `token` is a value flag on this pattern: from the
/// option table's declared arg (either spelling) or the usage-line
/// adjacency `<flag> <positional>`.
fn value_flag_arg(spec: &UsageSpec, vocab: &Vocab, token: &str) -> Option<String> {
    // Option-table declared arg: `--pkgmgr <package_manager>` line.
    if let Some(arg) = vocab
        .index_of(token)
        .and_then(|vi| vocab.syn[vi].arg_name.as_ref())
    {
        return Some(arg.clone());
    }
    // Usage-line adjacency from the pattern's own flag position.
    adjacency_on_patterns(spec, token)
}

fn adjacency_on_patterns(spec: &UsageSpec, token: &str) -> Option<String> {
    fn walk(seq: &[Element], flag: &str) -> Option<String> {
        for window in seq.windows(2) {
            if let (Element::Flag(f), Element::Positional { name, .. }) = (&window[0], &window[1])
                && f.trim_end_matches("...") == flag
            {
                return Some(name.clone());
            }
        }
        for el in seq {
            if let Element::Group { alternatives, .. } = el {
                for alt in alternatives {
                    if let Some(found) = walk(alt, flag) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }
    for p in &spec.patterns {
        for seq in &p.alternatives {
            if let Some(found) = walk(seq, token) {
                return Some(found);
            }
        }
    }
    None
}

/// Strict adjacency test: does this flag's pattern position feed a single
/// (non-repeatable) positional slot?
fn flag_feeds_single_positional(seq: &[Element], flag: &str) -> bool {
    fn walk(seq: &[Element], flag: &str) -> bool {
        for window in seq.windows(2) {
            let is_flag =
                matches!(&window[0], Element::Flag(f) if f.trim_end_matches("...") == flag);
            let feeds = matches!(&window[1], Element::Positional { repeat: false, .. });
            if is_flag && feeds {
                return true;
            }
        }
        // Flag at the end of a group branch: the parent's next slot decides.
        for (idx, el) in seq.iter().enumerate() {
            if let Element::Group { alternatives, .. } = el {
                for alt in alternatives {
                    let ends_with_flag = matches!(
                        alt.last(),
                        Some(Element::Flag(f)) if f.trim_end_matches("...") == flag
                    );
                    if ends_with_flag {
                        if matches!(
                            seq.get(idx + 1),
                            Some(Element::Positional { repeat: false, .. })
                        ) {
                            return true;
                        }
                    } else if walk(alt, flag) {
                        return true;
                    }
                }
            }
        }
        false
    }
    walk(seq, flag)
}

fn flag_like(token: &str) -> bool {
    token.starts_with('-') && token != "-"
}

fn flag_in_any_line(spec: &UsageSpec, flag: &str) -> bool {
    spec.patterns
        .iter()
        .any(|p| p.alternatives.iter().any(|seq| walk_has_flag(seq, flag)))
}

fn walk_has_flag(seq: &[Element], flag: &str) -> bool {
    seq.iter().any(|el| match el {
        Element::Flag(f) => f.trim_end_matches("...") == flag,
        Element::Group { alternatives, .. } => {
            alternatives.iter().any(|alt| walk_has_flag(alt, flag))
        }
        _ => false,
    })
}

/// Match a sequence against the positional word stream.
#[allow(clippy::too_many_arguments)]
fn seq_match(
    spec: &UsageSpec,
    seq: &[Element],
    ei: usize,
    words: &[String],
    wi: usize,
    seen: &HashMap<String, usize>,
    vocab: &Vocab,
    memo: &mut Memo,
) -> Option<(HashMap<String, serde_json::Value>, usize)> {
    if ei == seq.len() {
        return Some((HashMap::new(), wi));
    }
    let key = (ei, wi);
    if let Some(cached) = memo.get(&key) {
        return cached.clone();
    }
    let computed: Option<(HashMap<String, serde_json::Value>, usize)> = match &seq[ei] {
        Element::Program(name) => {
            let mut head = HashMap::new();
            let next_wi = program_next(spec, name, words, wi, &mut head)?;
            let (mut tail, n) = seq_match(spec, seq, ei + 1, words, next_wi, seen, vocab, memo)?;
            for (k, v) in head {
                tail.entry(k).or_insert(v);
            }
            Some((tail, n))
        }
        Element::Positional { name, repeat } => {
            if *repeat {
                let collected: Vec<String> = words[wi..].to_vec();
                let mut b = HashMap::new();
                b.insert(format!("<{name}>"), serde_json::json!(collected));
                b.insert(name.clone(), serde_json::json!(collected));
                Some((b, words.len()))
            } else {
                let value = words.get(wi)?;
                let mut b = HashMap::new();
                b.insert(format!("<{name}>"), serde_json::json!(value));
                b.insert(name.clone(), serde_json::json!(value));
                let (mut tail, next) =
                    seq_match(spec, seq, ei + 1, words, wi + 1, seen, vocab, memo)?;
                tail.insert(format!("<{name}>"), serde_json::json!(value));
                tail.insert(name.clone(), serde_json::json!(value));
                Some((tail, next))
            }
        }
        // Flags were already satisfied by extraction; the vocabulary check
        // happens there. Here a flag element must be seen.
        Element::Flag(f) => {
            let bare = f.trim_end_matches("...");
            let same_option = |a: &String, b: &String| match (vocab.index_of(a), vocab.index_of(b))
            {
                (Some(x), Some(y)) => x == y,
                _ => a == b,
            };
            let satisfied = seen.keys().any(|k| same_option(k, &bare.to_string()));
            if satisfied {
                seq_match(spec, seq, ei + 1, words, wi, seen, vocab, memo)
            } else {
                None
            }
        }
        Element::Group {
            optional,
            alternatives,
            ..
        } => {
            for alt in alternatives {
                // Branches bind no words themselves; a fresh memo per
                // branch keeps recursion shapes independent.
                let mut sub_memo: Memo = HashMap::new();
                if let Some((state, next)) =
                    seq_match(spec, alt, 0, words, wi, seen, vocab, &mut sub_memo)
                {
                    // A group branch succeeded; continue the host sequence.
                    if let Some((mut tail, host_next)) =
                        seq_match(spec, seq, ei + 1, words, next, seen, vocab, memo)
                    {
                        for (k, v) in state {
                            tail.entry(k).or_insert(v);
                        }
                        let result = Some((tail, host_next));
                        memo.insert(key, result.clone());
                        return result;
                    }
                }
            }
            if *optional {
                seq_match(spec, seq, ei + 1, words, wi, seen, vocab, memo)
            } else {
                None
            }
        }
    };
    memo.insert(key, computed.clone());
    computed
}

/// Program token / literal word handling: returns the next word index and,
/// for literal repeats (`a...`), the count binding.
fn program_next(
    spec: &UsageSpec,
    name: &str,
    words: &[String],
    wi: usize,
    bindings: &mut HashMap<String, serde_json::Value>,
) -> Option<usize> {
    // Literal repeat (`a...`).
    if let Some(base) = name.strip_suffix("...") {
        let mut count = 0usize;
        while words.get(wi + count).map(|w| w == base).unwrap_or(false) {
            count += 1;
        }
        bindings.insert(base.to_string(), serde_json::json!(count));
        return Some(wi + count);
    }

    let spec_prog = spec.program.as_deref().unwrap_or(name);
    if ei_is_head(wi) {
        // The pattern opens with the spec program: the invocation consumed
        // that head, so this element matches zero word-stream tokens.
        if name == spec_prog {
            return Some(wi);
        }
        // A leading literal that is not the program still needs its word.
        return match words.get(wi) {
            Some(w) if w == name => Some(wi + 1),
            _ => None,
        };
    }
    if words.get(wi).is_some_and(|w| w == name) {
        Some(wi + 1)
    } else {
        None
    }
}

/// Head position of the word stream (the invocation's program was here).
fn ei_is_head(wi: usize) -> bool {
    wi == 0
}

/// Build the vocabulary, enriching the option table with args discovered by
/// usage-line adjacency (`--pkgmgr <pm>` in usage, no `<pm>` in Options).
fn build_vocab(spec: &UsageSpec) -> Vocab {
    let mut spelling: HashMap<String, usize> = HashMap::new();
    let mut syn: Vec<OptionSyn> = Vec::new();

    for def in &spec.options {
        let mut spellings = Vec::new();
        if let Some(s) = &def.short {
            spellings.push(s.clone());
        }
        if let Some(l) = &def.long {
            spellings.push(l.clone());
        }
        // Enrich: usage adjacency may reveal an arg the table line lacked.
        let mut arg_name = def.arg.clone();
        if arg_name.is_none() {
            for s in &spellings {
                if let Some(found) = adjacency_on_patterns(spec, s) {
                    arg_name = Some(found);
                    break;
                }
            }
        }
        let idx = syn.len();
        for s in &spellings {
            spelling.insert(s.clone(), idx);
        }
        syn.push(OptionSyn {
            spellings,
            arg_name,
        });
    }
    Vocab { spelling, syn }
}
