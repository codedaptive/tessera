use super::has_synthesis_pattern;

#[test]
fn synthesis_wiring_go_paths_match_without_content() {
    assert!(has_synthesis_pattern("a.go", ""));
    assert!(has_synthesis_pattern("nested/main.go", "fn main() {}"));
    assert!(!has_synthesis_pattern("a.go.bak", ""));
}

#[test]
fn synthesis_wiring_each_declaration_word_matches() {
    for word in [
        "class", "interface", "protocol", "trait", "impl", "extends", "implements", "expect",
        "actual",
    ] {
        assert!(has_synthesis_pattern("a.rs", &format!("before ({word}) after")), "{word}");
    }
}

#[test]
fn synthesis_wiring_only_whole_case_sensitive_words_match() {
    for content in [
        "fn main() {}",
        "implementation",
        "className",
        "subinterface",
        "_trait",
        "expect2",
        "Actual",
        "",
    ] {
        assert!(!has_synthesis_pattern("a.rs", content), "{content}");
    }
    assert!(has_synthesis_pattern("a.rs", "impl S {}"));
}
