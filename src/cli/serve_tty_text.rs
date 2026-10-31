//! What `serve --mcp` prints when a person runs it in a terminal.

/// The fork's explanation (src/bin/codegraph.ts, `serve --mcp` with an interactive stdin), as written to
/// stderr without its colour codes. Without it a person who typed the command would see it wait silently for
/// JSON-RPC on stdin, which reads as broken; an agent's pipe is never a terminal, so agents never see it.
pub(crate) const SERVE_TTY_TEXT: &str = "
CodeGraph MCP server

This is the MCP server your AI agent (Claude Code, Cursor, Codex, opencode, …)
starts automatically — you don't run it yourself.

It's already wired up by codegraph install. To check on things:
  codegraph status   — is this project indexed and healthy?
  codegraph daemon   — show or stop the background MCP server

(Running it directly only does something when an MCP client drives it over stdin.)
";
