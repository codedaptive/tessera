use super::table_header::table_header;

fn keys(keys: &[&str]) -> Option<Vec<String>> {
    Some(keys.iter().map(|k| (*k).to_owned()).collect())
}

#[test]
fn zut_header_keys_with_whitespace_comment_and_quotes() {
    assert_eq!(table_header("[mcp_servers.codegraph]"), keys(&["mcp_servers", "codegraph"]));
    assert_eq!(table_header("  [ mcp_servers . \"codegraph\" ]  # mine"), keys(&["mcp_servers", "codegraph"]));
    assert_eq!(table_header("['mcp_servers'.codegraph.env]"), keys(&["mcp_servers", "codegraph", "env"]));
}

#[test]
fn zut_not_a_table_header() {
    for line in [
        "[[mcp_servers.codegraph]]", "# [mcp_servers.codegraph]", "x = \"[a]\"", "[a] x", "[a", "[]", "",
        "[a]]",
    ] {
        assert_eq!(table_header(line), None, "{line:?}");
    }
}
