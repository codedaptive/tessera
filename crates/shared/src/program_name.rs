//! `PROGRAM_NAME`: what user-facing text calls this program when it tells a person which command to run.

/// The product's command name: `ccting`. Every hint of the form "run `<name> sync`" or
/// "`<name> init -i`" in a lane's output uses this, never a literal, so the name is one line to change. It is not the
/// MCP side: the MCP tools have their own names without a prefix (`explore`, `node`, ...), which a client
/// registering the server as `ccting` sees as `mcp__ccting__explore`.
pub const PROGRAM_NAME: &str = "ccting";
