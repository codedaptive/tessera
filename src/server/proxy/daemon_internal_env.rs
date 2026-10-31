//! The variable that marks the detached server process.

/// `CODEGRAPH_DAEMON_INTERNAL`: set by `spawn_detached_server` on the process it starts. With it, `serve --mcp`
/// is the machine server itself and never starts another; without it, `serve --mcp` is a launcher.
pub const DAEMON_INTERNAL_ENV: &str = "CODEGRAPH_DAEMON_INTERNAL";
