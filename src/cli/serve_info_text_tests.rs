use super::serve_info_text::SERVE_INFO_TEXT;

#[test]
fn tells_how_to_start_the_server_and_how_to_configure_a_client() {
    assert!(SERVE_INFO_TEXT
        .starts_with("\nCodeGraph MCP Server\n\nℹ Use --mcp flag to start the MCP server\n"));
    assert!(SERVE_INFO_TEXT.contains("      \"args\": [\"serve\", \"--mcp\"]\n"));
    assert!(SERVE_INFO_TEXT.contains("Available tools:\n  codegraph_explore   - Primary: source of the relevant symbols for any question\n"));
    assert!(SERVE_INFO_TEXT.ends_with("  codegraph_status    - Get index status\n"));
}
