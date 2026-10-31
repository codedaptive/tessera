use super::serve_info_text::serve_info_text;
use super::{ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn tells_how_to_start_the_server_and_how_to_configure_a_client() {
    let text = serve_info_text(&UNICODE_GLYPHS);
    assert!(
        text.starts_with("\nCodeGraph MCP Server\n\nℹ Use --mcp flag to start the MCP server\n")
    );
    assert!(text.contains("      \"args\": [\"serve\", \"--mcp\"]\n"));
    assert!(text.contains("Available tools:\n  codegraph_explore   - Primary: source of the relevant symbols for any question\n"));
    assert!(text.ends_with("  codegraph_status    - Get index status\n"));
}

#[test]
fn the_info_line_takes_the_terminals_glyph() {
    let text = serve_info_text(&ASCII_GLYPHS);
    assert!(
        text.starts_with("\nCodeGraph MCP Server\n\n[i] Use --mcp flag to start the MCP server\n")
    );
    assert!(text.is_ascii());
}
