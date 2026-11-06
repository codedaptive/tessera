//! `PROGRAM_NAME`: what user-facing text calls this program when it tells a person which command to run.

/// The name of the shipped binary (the CodeGraph fork's was `codegraph`). Every hint of the form "run `<name> sync`" or
/// "`<name> init -i`" in a lane's output uses this, never a literal, so the name is one line to change. It is not the
/// MCP side: the tools stay `codegraph_explore`, `codegraph_node` and so on, and the server keeps answering to
/// `mcp__codegraph__.*`, because clients are configured with those names (docs/MISSION: the same MCP tools).
pub const PROGRAM_NAME: &str = "tessera";
