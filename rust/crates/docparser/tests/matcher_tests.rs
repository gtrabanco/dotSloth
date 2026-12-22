//! Matcher behavior tests — arg semantics, options table, ambiguity policy.
//!
//! Written before the implementation (tests-first workflow).

use docparser::matcher::{MatchError, MatchResult, MatchStatus, match_argv};
use docparser::{UsageSpec, parse};

fn spec(text: &str) -> UsageSpec {
    parse(text).expect("parse ok").spec
}

#[test]
fn option_table_flags_match_without_usage_patterns() {
    // A flag declared in Options works even on a line that doesn't list it —
    // standard docopt semantics.
    let s =
        spec("##? prog\n##?\n##? Usage:\n##?   prog\n##? Options:\n##?   -h --help  Show help\n");
    let argv = vec!["-h".to_string()];
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
}

#[test]
fn option_table_flags_may_appear_on_a_usage_line_without_declaration() {
    // Standard docopt semantic: usage line alone is enough for flags.
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog --debug\n");
    let r = match_argv(&s, &vec!["--debug".to_string()]);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
}

#[test]
fn repeated_group_captures_into_repeated_key() {
    // [<package_managers>...] binds a repeated key.
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog [<package_managers>...]\n");
    let argv: Vec<String> = ["cargo", "brew"].iter().map(|s| s.to_string()).collect();
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
    if let Ok(MatchResult::Match { bindings, .. }) = r {
        assert_eq!(
            bindings.get("<package_managers>"),
            Some(&serde_json::json!(["cargo", "brew"]))
        );
    }
}

#[test]
fn repeated_flag_lands_in_the_repeated_key() {
    // bracket group with repeated flag: prog [-v]...
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog [-v]...\n");
    let argv: Vec<String> = ["-v", "-v"].iter().map(|s| s.to_string()).collect();
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
    if let Ok(MatchResult::Match { bindings, .. }) = r {
        assert_eq!(bindings.get("-v"), Some(&serde_json::json!(2)));
    }
}

#[test]
fn ambiguous_two_positionals_followed_by_repeat_matches_greedily() {
    // dot <context> <script> [<args>...]: two required positionals + tail.
    // fork semantics for ambiguity: first match wins.
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog <context> <script> [<args>...]\n");
    let argv: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
    if let Ok(MatchResult::Match { bindings, .. }) = r {
        assert_eq!(
            bindings.get("<context>").and_then(|b| b.as_str()),
            Some("a")
        );
        assert_eq!(bindings.get("<script>").and_then(|b| b.as_str()), Some("b"));
        assert_eq!(bindings.get("<args>"), Some(&serde_json::json!(["c"])));
    }
}

#[test]
fn ambiguous_two_positionals_followed_by_repeat_can_bind_tail_empty() {
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog <context> <script> [<args>...]\n");
    let argv: Vec<String> = ["a", "b"].iter().map(|s| s.to_string()).collect();
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
}

#[test]
fn ambiguous_two_positionals_only_fails_when_insufficient() {
    // With only one argv token and two required positionals, fail with no_match.
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog <context> <script>\n");
    let argv = vec!["a".to_string()];
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Err(MatchError::NoMatch)));
}

#[test]
fn option_with_value_binds_its_value() {
    let s = spec(
        "##? prog\n##?\n##? Usage:\n##?   prog [--pkgmgr <manager>]\n##? Options:\n##?      --pkgmgr <manager>  Force a package manager\n",
    );
    let argv: Vec<String> = ["--pkgmgr", "cargo"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
    if let Ok(MatchResult::Match { bindings, .. }) = r {
        assert_eq!(
            bindings.get("<manager>").and_then(|b| b.as_str()),
            Some("cargo")
        );
    }
}

#[test]
fn option_before_value_like_clap_is_rejected() {
    // `--flag value` where flag takes no value → strict NoMatch (no clap-like
    // rescue), documented behavior for this unit.
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog [--force] <pkg>\n");
    let argv: Vec<String> = ["--force", "git"].iter().map(|s| s.to_string()).collect();
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Err(MatchError::NoMatch)));
}
#[test]
fn optional_flag_pair_bracket_group() {
    // [-h | --help] group: either form satisfies it.
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog [-h | --help]\n");
    for arg in ["-h", "--help"] {
        let argv = vec![arg.to_string()];
        assert!(matches!(
            match_argv(&s, &argv),
            Ok(MatchResult::Match { .. })
        ));
    }
}

#[test]
fn unknown_flag_in_group_branch_is_not_forced() {
    // (a | b) with argv c: no branch works → NoMatch, never a partial match.
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog (a | b)\n");
    let argv = vec!["c".to_string()];
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Err(MatchError::NoMatch)));
}

#[test]
fn count_arguments_style_program_line_like_which() {
    // positional-only fixture: which <packages_names>...
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog <packages_names>...\n");
    let argv: Vec<String> = ["cargo", "brew"].iter().map(|s| s.to_string()).collect();
    if let Ok(MatchResult::Match { status, .. }) = match_argv(&s, &argv) {
        assert!(matches!(status, MatchStatus::Success));
    } else {
        panic!("expected match");
    }
}

#[test]
fn unknown_top_level_flag_gives_unknown_flag_error() {
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog\n");
    let argv = vec!["--unknown".to_string()];
    assert!(matches!(
        match_argv(&s, &argv),
        Err(MatchError::UnknownFlag(_))
    ));
}

#[test]
fn partial_among_multiple_patterns_first_match_wins() {
    // Two patterns; first that fits wins (docopt "first match" semantics).
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog <x>\n##?   prog <x> <y>\n");
    let argv: Vec<String> = ["1", "2"].iter().map(|s| s.to_string()).collect();
    let r = match_argv(&s, &argv);
    assert!(matches!(r, Ok(MatchResult::Match { .. })));
    if let Ok(MatchResult::Match { bindings, .. }) = r {
        assert_eq!(bindings.get("<x>").and_then(|b| b.as_str()), Some("1"));
        assert_eq!(bindings.get("<y>").and_then(|b| b.as_str()), Some("2"));
    }
}

#[test]
fn repeat_count_for_repeated_flags() {
    // Real fixture shape: `brew cleanup [-p | --prompt | --never-prompt | -n] [<path>]`
    let s = spec(
        "##? prog\n##?\n##? Usage:\n##?   prog cleanup [-p | --prompt | --never-prompt | -n] [<path>]\n",
    );
    let argv: Vec<String> = ["cleanup", "-n"].iter().map(|s| s.to_string()).collect();
    assert!(matches!(
        match_argv(&s, &argv),
        Ok(MatchResult::Match { .. })
    ));
}

#[test]
fn option_equivalents_bound_by_canonical_key() {
    // -h and --help are the same option: both bind the same boolean key.
    let s = spec(
        "##? prog\n##?\n##? Usage:\n##?   prog [-h | --help]\n##? Options:\n##?   -h --help  Show help\n",
    );
    for arg in ["-h", "--help"] {
        let argv = vec![arg.to_string()];
        if let Ok(MatchResult::Match { bindings, .. }) = match_argv(&s, &argv) {
            let long = bindings.get("--help").and_then(|b| b.as_bool());
            let short = bindings.get("-h").and_then(|b| b.as_bool());
            assert!(
                long == Some(true) || short == Some(true),
                "{arg} must surface its boolean"
            );
        } else {
            panic!("{arg} should match the [-h | --help] group");
        }
    }
}

#[test]
fn usage_lines_may_share_positional_names_across_patterns() {
    let s = spec("##? prog\n##?\n##? Usage:\n##?   prog <x> <y>\n##?   prog <x>\n");
    let argv = vec!["1".to_string()];
    assert!(matches!(
        match_argv(&s, &argv),
        Ok(MatchResult::Match { .. })
    ));
}
