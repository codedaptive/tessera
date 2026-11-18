use super::toml_mcp_entry::{add_toml_mcp_entry, has_toml_codegraph_entry, remove_toml_mcp_entry};

#[test]
fn zut_detects_only_trimmed_codegraph_table_header() {
    assert!(has_toml_codegraph_entry("  [mcp_servers.codegraph]  \ncommand = \"x\"\n"));
    assert!(!has_toml_codegraph_entry("# [mcp_servers.codegraph]\n[mcp_servers.other]\n"));
}

#[test]
fn zut_add_escapes_basic_string_and_separates_tables() {
    assert_eq!(add_toml_mcp_entry("[other]\nx = 1\n", "a\"b\\c"), "[other]\nx = 1\n\n[mcp_servers.codegraph]\ncommand = \"a\\\"b\\\\c\"\nargs = [\"serve\", \"--mcp\"]\n");
}

#[test]
fn zut_remove_round_trips_input_and_preserves_following_table() {
    for text in ["", "x = 1\n", "x = 1\n\n", "[other]\nx = 1\n"] {
        let added = add_toml_mcp_entry(text, "/bin/tessera");
        assert_eq!(remove_toml_mcp_entry(&added, "/bin/tessera").as_deref(), Some(text));
        let with_after = format!("{added}[after]\ny = 2\n");
        assert_eq!(remove_toml_mcp_entry(&with_after, "/bin/tessera"), Some(format!("{text}[after]\ny = 2\n")));
    }
    // A text without its final newline gets one from add, which remove keeps.
    let added = add_toml_mcp_entry("x = 1", "/bin/tessera");
    assert_eq!(added, "x = 1\n\n[mcp_servers.codegraph]\ncommand = \"/bin/tessera\"\nargs = [\"serve\", \"--mcp\"]\n");
    assert_eq!(remove_toml_mcp_entry(&added, "/bin/tessera").as_deref(), Some("x = 1\n"));
    assert_eq!(add_toml_mcp_entry("x = 1\n\n", "/c"), "x = 1\n\n\n[mcp_servers.codegraph]\ncommand = \"/c\"\nargs = [\"serve\", \"--mcp\"]\n");
}

#[test]
fn zut_remove_refuses_foreign_or_missing_entry() {
    let text = add_toml_mcp_entry("", "/foreign");
    assert_eq!(remove_toml_mcp_entry(&text, "/ours"), None);
    assert_eq!(remove_toml_mcp_entry("[other]\nx = 1\n", "/ours"), None);
}
