//! Parser tests: usage-block text → `UsageSpec`.
//!
//! Written before the implementation (tests-first workflow). Fixtures are
//! copied verbatim from repository scripts.

use docparser::matcher;
use docparser::{
    Element, ParseError, Pattern, Usage,
    matcher::{MatchError, MatchResult, match_argv},
};

fn spec_of(text: &str) -> docparser::UsageSpec {
    docparser::parse(text).expect("parse should succeed").spec
}

fn pattern_texts(spec: &docparser::UsageSpec) -> Vec<Vec<String>> {
    spec.patterns
        .iter()
        .flat_map(|p| p.alternatives.iter())
        .map(|seq| {
            seq.iter()
                .map(|e| match e {
                    Element::Program(s) => format!("prog:{s}"),
                    Element::Positional { name, repeat } => {
                        if *repeat {
                            format!("<{name}>...")
                        } else {
                            format!("<{name}>")
                        }
                    }
                    Element::Flag(f) => f.clone(),
                    Element::Group { optional, .. } => {
                        if *optional {
                            "[group]".into()
                        } else {
                            "(group)".into()
                        }
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn parses_fixture_scripts_shell_bash() {
    let spec = spec_of(include_str!("../tests/fixtures/scripts_shell_bash.sh"));

    // Every usage line yields one alternative; the program tokens normalize.
    let alts = pattern_texts(&spec)
        .iter()
        .map(|a| a.join(" "))
        .collect::<Vec<_>>();
    assert!(alts.contains(&"prog:bash [group]".to_string()), "{alts:?}");
    assert_eq!(
        alts.iter().filter(|a| *a == "prog:bash [group]").count(),
        2,
        "{alts:?}"
    );
    assert!(
        alts.contains(&"prog:bash prog:test_performance".to_string()),
        "{alts:?}"
    );
    assert_eq!(spec.program.as_deref(), Some("bash"));
    // The options table carries the -h/--help and -v/--version pairs.
    let declared = spec.declared_option_names();
    assert!(declared.contains(&"-h") && declared.contains(&"--help"));
    assert!(declared.contains(&"-v") && declared.contains(&"--version"));
    // The version stamp line is not an option definition.
    assert!(spec.options.iter().all(|o| o.version.is_none()));
}

#[test]
fn parses_fixture_bin_dot_multi_alternative_lines() {
    let spec = spec_of(include_str!("../tests/fixtures/bin_dot"));

    let alts = pattern_texts(&spec)
        .iter()
        .map(|a| a.join(" "))
        .collect::<Vec<_>>();
    assert!(alts.contains(&"prog:dot <context> <script> <args>...".to_string()));
    assert!(alts.contains(&"prog:dot".to_string()));
    assert!(alts.contains(&"prog:dot prog:self-update".to_string()));
    assert!(alts.contains(&"prog:dot --prefix".to_string()));
    // `dot -h | --help` line → element-level alternation, program once.
    let line = alts
        .iter()
        .find(|a| a.starts_with("prog:dot -h"))
        .expect("dot -h | --help line");
    assert_eq!(line.matches("prog:dot").count(), 1, "{line}");
}

#[test]
fn parses_fixture_scripts_package_add_option_with_value() {
    let spec = spec_of(include_str!("../tests/fixtures/scripts_package_add.sh"));

    //  add [-s | --skip-recipe] [--pkgmgr <package_manager>] [--force] <pkgs>...
    let alts = pattern_texts(&spec)
        .iter()
        .map(|a| a.join(" "))
        .collect::<Vec<_>>();
    let line = alts
        .iter()
        .find(|a| a.contains("<packages_names>..."))
        .expect("add <packages_names>... line");
    assert!(line.contains("[group]"), "bracket groups present: {line}");
    assert!(line.contains("<packages_names>..."), "{line}");

    // `--pkgmgr <package_manager>` binds a value.
    let pkgmgr = spec
        .options
        .iter()
        .find(|o| o.long.as_deref() == Some("--pkgmgr"))
        .expect("--pkgmgr option");
    assert_eq!(pkgmgr.arg.as_deref(), Some("package_manager"));
    assert_eq!(pkgmgr.short.as_deref(), None);
}

#[test]
fn parses_fixture_scripts_core_lint_nested_alternation_group() {
    let spec = spec_of(include_str!("../tests/fixtures/scripts_core_lint.sh"));

    let alts = pattern_texts(&spec)
        .iter()
        .map(|a| a.join(" "))
        .collect::<Vec<_>>();
    //  lint [[-n | --names] | [-p | --patch]] [-d | --dotfiles] <all_files>...
    let line = alts
        .iter()
        .find(|a| a.contains("<all_files>..."))
        .expect("lint all_files line");
    // One top-level bracket group: the nested [[-n | --names] | [-p |
    // --patch]] alternation renders as a single [group] token.
    assert_eq!(line.matches("[group]").count(), 1, "{line}");
}

#[test]
fn parses_fixture_scripts_core_loader_required_group() {
    let spec = spec_of(include_str!("../tests/fixtures/scripts_core_loader.sh"));

    let alts = pattern_texts(&spec)
        .iter()
        .map(|a| a.join(" "))
        .collect::<Vec<_>>();
    //  loader (zsh | zshrc) [--modify]
    let line = alts
        .iter()
        .find(|a| a.contains("(group)") && a.contains("[group]"))
        .expect("loader (zsh | zshrc) [--modify] line");
    assert!(line.contains("[group]"), "the optional --modify: {line}");
}

#[test]
fn parses_separator_only_and_programless_lines() {
    // A usage line that is only `-h | --help` (no program token anywhere).
    let err = docparser::parse("##? Usage:\n##?   -h | --help\n##? Options:\n##?   -h --help\n")
        .unwrap_err();
    assert!(matches!(err, ParseError::NoProgramToken));

    // No patterns at all → error, not an empty spec.
    let err = docparser::parse("##? Some tool\n##?\n").unwrap_err();
    assert!(matches!(err, ParseError::NoUsagePatterns));
}

#[test]
fn parses_empty_usage_section_is_an_error() {
    let err = docparser::parse("##? Usage:\n##? Options:\n##?   -h --help\n").unwrap_err();
    assert!(matches!(err, ParseError::NoUsagePatterns));
    assert!(docparser::parse("##? Usage:\n").is_err());
}

#[test]
fn parses_description_section_is_captured() {
    // The first section's body line before Usage: is the description.
    let usage =
        docparser::parse(include_str!("../tests/fixtures/scripts_shell_bash.sh")).expect("parse");
    assert_eq!(usage.description.as_deref(), Some("BASH helpers"));
}

#[test]
fn parses_version_stamp_not_confused_with_option() {
    // The `#? v1.0.0` line is outside the ##? block; the options table
    // contains only real options.
    let spec = spec_of(include_str!("../tests/fixtures/scripts_shell_bash.sh"));
    assert_eq!(spec.options.len(), 2);
}

#[test]
fn matcher_matches_fixture_bash_test_performance() {
    let usage =
        docparser::parse(include_str!("../tests/fixtures/scripts_shell_bash.sh")).expect("parse");
    let argv = vec!["test_performance".to_string()];
    let result = matcher::match_argv(&usage.spec, &argv);
    assert!(
        matches!(result, Ok(MatchResult::Match { .. })),
        "should match"
    );
}

#[test]
fn matcher_verbatim_fixture_line_behaves_like_docopts() {
    // bin/dot's real dispatch shape: `dot shell bash test_performance` binds
    // both positionals and the repeat tail.
    let spec = spec_of(include_str!("../tests/fixtures/bin_dot"));
    let argv: Vec<String> = ["shell", "bash", "test_performance"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let match_result = matcher::match_argv(&spec, &argv);
    assert!(matches!(match_result, Ok(MatchResult::Match { .. })));
    if let Ok(MatchResult::Match { bindings, .. }) = match_result {
        assert_eq!(
            bindings.get("context").and_then(|b| b.as_str()),
            Some("shell")
        );
        assert_eq!(
            bindings.get("script").and_then(|b| b.as_str()),
            Some("bash")
        );
    }
}

#[test]
fn matcher_rejects_unknown_flag_with_error() {
    let usage =
        docparser::parse(include_str!("../tests/fixtures/scripts_shell_bash.sh")).expect("parse");
    let argv = vec!["--bogusflag".to_string()];
    let err = matcher::match_argv(&usage.spec, &argv).unwrap_err();
    assert!(matches!(err, MatchError::UnknownFlag(_)));
}
