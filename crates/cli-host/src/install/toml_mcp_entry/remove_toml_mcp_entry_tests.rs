use super::{add_toml_mcp_entry::add_toml_mcp_entry, remove_toml_mcp_entry::remove_toml_mcp_entry};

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

#[test]
fn zut_remove_header_with_comment() {
    let text = "before = 1\n[mcp_servers.codegraph] # mine\ncommand = \"/ours\"\n[after]\nx = 1\n";
    assert_eq!(remove_toml_mcp_entry(text, "/ours").as_deref(), Some("before = 1\n[after]\nx = 1\n"));
}

#[test]
fn zut_remove_quoted_header() {
    let text = "[mcp_servers.\"codegraph\"]\ncommand = \"/ours\"\n[after]\nx = 1\n";
    assert_eq!(remove_toml_mcp_entry(text, "/ours").as_deref(), Some("[after]\nx = 1\n"));
}

#[test]
fn zut_remove_never_removes_a_subtable_or_foreign_command() {
    assert_eq!(remove_toml_mcp_entry("[mcp_servers.codegraph.env]\ncommand = \"/ours\"\n", "/ours"), None);
    assert_eq!(remove_toml_mcp_entry("[mcp_servers.\"codegraph\"]\ncommand = \"/foreign\"\n", "/ours"), None);
}

#[test]
fn zut_remove_skips_a_header_inside_a_multiline_value() {
    let text = "[other]\nnote = \"\"\"\n[mcp_servers.codegraph]\ncommand = \"/ours\"\n\"\"\"\n";
    assert_eq!(remove_toml_mcp_entry(text, "/ours"), None);
}

#[test]
fn zut_remove_takes_a_multiline_array_with_our_block() {
    let text = "[mcp_servers.codegraph]\ncommand = \"/ours\"\nargs = [\n  [\"x\"],\n]\n[after]\nx = 1\n";
    assert_eq!(remove_toml_mcp_entry(text, "/ours").as_deref(), Some("[after]\nx = 1\n"));
}

#[test]
fn zut_remove_takes_a_multiline_string_holding_a_header_with_our_block() {
    let text = "x = 1\n\n[mcp_servers.codegraph]\ncommand = \"/ours\"\nnote = \"\"\"\n[x]\n\"\"\"\n[after]\ny = 2\n";
    assert_eq!(remove_toml_mcp_entry(text, "/ours").as_deref(), Some("x = 1\n[after]\ny = 2\n"));
}

#[test]
fn zut_remove_ignores_our_command_line_inside_a_multiline_string() {
    let text = "[mcp_servers.codegraph]\ncommand = \"/foreign\"\nnote = '''\ncommand = \"/ours\"\n'''\n";
    assert_eq!(remove_toml_mcp_entry(text, "/ours"), None);
}
