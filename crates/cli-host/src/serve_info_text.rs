//! What `serve` without `--mcp` prints.

use ::cli_support::Glyphs;
use ::shared::UNATTENDED_PROGRAM_NAME;

/// The fork's `serve` info text (src/bin/codegraph.ts, the `serve` action without `--mcp`), as written to
/// stderr without its colour codes, with `glyphs`' info glyph on the hint line as the fork's `info()` prints
/// it; stdout stays clean for any piped use. The tool list is the fork's.
pub(crate) fn serve_info_text(glyphs: &Glyphs) -> String {
    format!(
        r#"
CodeGraph MCP Server

{} Use --mcp flag to start the MCP server

To use with Claude Code, add to your MCP configuration:

{{
  "mcpServers": {{
    "codegraph": {{
      "command": "{UNATTENDED_PROGRAM_NAME}",
      "args": ["serve", "--mcp"]
    }}
  }}
}}

Available tools:
  codegraph_explore   - Primary: source of the relevant symbols for any question
  codegraph_search    - Search for code symbols
  codegraph_callers   - Find callers of a symbol
  codegraph_callees   - Find what a symbol calls
  codegraph_impact    - Analyze impact of changes
  codegraph_node      - Get symbol details
  codegraph_files     - Get project file structure
  codegraph_status    - Get index status
"#,
        glyphs.info
    )
}
