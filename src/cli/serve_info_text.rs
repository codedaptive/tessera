//! What `serve` without `--mcp` prints.

/// The fork's `serve` info text (src/bin/codegraph.ts, the `serve` action without `--mcp`), as written to
/// stderr without its colour codes; stdout stays clean for any piped use. The tool list is the fork's.
pub(crate) const SERVE_INFO_TEXT: &str = r#"
CodeGraph MCP Server

ℹ Use --mcp flag to start the MCP server

To use with Claude Code, add to your MCP configuration:

{
  "mcpServers": {
    "codegraph": {
      "command": "codegraph",
      "args": ["serve", "--mcp"]
    }
  }
}

Available tools:
  codegraph_explore   - Primary: source of the relevant symbols for any question
  codegraph_search    - Search for code symbols
  codegraph_callers   - Find callers of a symbol
  codegraph_callees   - Find what a symbol calls
  codegraph_impact    - Analyze impact of changes
  codegraph_node      - Get symbol details
  codegraph_files     - Get project file structure
  codegraph_status    - Get index status
"#;
