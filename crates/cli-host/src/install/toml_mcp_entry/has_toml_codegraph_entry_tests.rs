use super::has_toml_codegraph_entry::has_toml_codegraph_entry;

#[test]
fn zut_detects_only_trimmed_codegraph_table_header() {
    assert!(has_toml_codegraph_entry("  [mcp_servers.codegraph]  \ncommand = \"x\"\n"));
    assert!(!has_toml_codegraph_entry("# [mcp_servers.codegraph]\n[mcp_servers.other]\n"));
}
