//! Candidates: the matched pattern's targets, then the specifier read from a declared baseUrl.

use super::{alias_and_base_url_candidates, AliasMap, AliasPattern};

fn map(declares_base_url: bool) -> AliasMap {
    AliasMap {
        base_url: "src".into(),
        declares_base_url,
        patterns: vec![AliasPattern {
            prefix: "@/".into(),
            suffix: String::new(),
            has_wildcard: true,
            replacements: vec!["lib/*".into()],
        }],
    }
}

#[test]
fn a_declared_base_url_adds_the_specifier_after_the_pattern_targets() {
    assert_eq!(
        alias_and_base_url_candidates("@/a", &map(true)),
        ["src/lib/a", "src/@/a"]
    );
}

#[test]
fn without_a_declared_base_url_only_the_pattern_applies() {
    assert_eq!(
        alias_and_base_url_candidates("@/a", &map(false)),
        ["src/lib/a"]
    );
    assert!(alias_and_base_url_candidates("other", &map(false)).is_empty());
}

#[test]
fn an_empty_or_escaping_base_url_candidate_is_dropped() {
    let mut aliases = map(true);
    aliases.base_url = String::new();
    assert!(alias_and_base_url_candidates(".", &aliases).is_empty());
    assert!(alias_and_base_url_candidates("../x", &aliases).is_empty());
}
