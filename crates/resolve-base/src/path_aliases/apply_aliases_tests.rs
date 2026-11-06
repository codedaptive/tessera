//! Port of path-alias-overlap.test.ts (the unit cases): a wildcard whose prefix and suffix overlap.

use super::{apply_aliases, AliasMap, AliasPattern};

fn map(base_url: &str, patterns: &[(&str, &str, bool, &[&str])]) -> AliasMap {
    AliasMap {
        base_url: base_url.into(),
        declares_base_url: true,
        patterns: patterns
            .iter()
            .map(|(prefix, suffix, has_wildcard, targets)| AliasPattern {
                prefix: (*prefix).into(),
                suffix: (*suffix).into(),
                has_wildcard: *has_wildcard,
                replacements: targets.iter().map(|t| (*t).into()).collect(),
            })
            .collect(),
    }
}

#[test]
fn does_not_match_a_specifier_that_leaves_nothing_for_the_wildcard() {
    let aliases = map("src", &[("@x/", "/index", true, &["widgets/*/index"])]);
    assert!(apply_aliases("@x/index", &aliases).is_empty());
    assert_eq!(
        apply_aliases("@x/button/index", &aliases),
        ["src/widgets/button/index"]
    );
}

#[test]
fn falls_through_to_the_next_pattern_that_does_match() {
    let aliases = map(
        "src",
        &[
            ("@x/", "/index", true, &["widgets/*/index"]),
            ("@x/", "", true, &["lib/*"]),
        ],
    );
    assert_eq!(apply_aliases("@x/index", &aliases), ["src/lib/index"]);
    assert_eq!(
        apply_aliases("@x/button/index", &aliases),
        ["src/widgets/button/index"]
    );
}

#[test]
fn still_accepts_an_empty_capture_when_the_specifier_is_exactly_the_prefix_plus_the_suffix() {
    let aliases = map("src", &[("@x/", "/index", true, &["widgets/*/index"])]);
    assert_eq!(apply_aliases("@x//index", &aliases), ["src/widgets/index"]);
}

#[test]
fn a_literal_pattern_must_match_exactly() {
    let aliases = map(
        "",
        &[("config", "", false, &["src/config.ts", "alt/config.ts"])],
    );
    assert_eq!(
        apply_aliases("config", &aliases),
        ["src/config.ts", "alt/config.ts"]
    );
    assert!(apply_aliases("config/x", &aliases).is_empty());
}

#[test]
fn a_rewrite_that_escapes_the_project_is_skipped_but_a_dotted_folder_is_not() {
    let aliases = map(
        "",
        &[
            ("@out/", "", true, &["../outside/*"]),
            ("@in/", "", true, &["..generated/*"]),
        ],
    );
    assert!(apply_aliases("@out/x", &aliases).is_empty());
    assert_eq!(apply_aliases("@in/x", &aliases), ["..generated/x"]);
}
