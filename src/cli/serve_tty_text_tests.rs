use super::serve_tty_text::SERVE_TTY_TEXT;

#[test]
fn explains_that_the_agent_starts_the_server() {
    assert!(SERVE_TTY_TEXT
        .starts_with("\nCodeGraph MCP server\n\nThis is the MCP server your AI agent"));
    assert!(SERVE_TTY_TEXT.contains("starts automatically — you don't run it yourself.\n"));
    assert!(SERVE_TTY_TEXT.ends_with(
        "(Running it directly only does something when an MCP client drives it over stdin.)\n"
    ));
}
