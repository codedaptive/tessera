//! CLI: the command line. `serve` (`serve --mcp [--focus <dir>]... [-p <path>]`), the MCP server an agent
//! launches for itself (the proxy to the machine server, the machine server itself, or a direct session),
//! `botlink`, one MCP operation per process for agents that cannot hold an MCP connection,
//! `worktree-hook`, the worktree PreToolUse hook, and `builder`, the index builder process the server starts.

pub mod registry;

pub mod run;
pub use run::run;
#[cfg(test)]
mod run_tests;
