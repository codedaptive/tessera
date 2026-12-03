//! The trait a CLI-only command implements to be answered by the server.

use super::{CliCommandAnswer, CliCommandCall};

/// One CLI-only command (server spec rule 39, third bullet): the server computes its whole output and exit code,
/// with the command's own renderers, and the CLI prints them. Registered in the `ToolRegistry` by name
/// (`register_cli_command`); never an MCP tool, never in `tools/list`. `Send + Sync` because a session is served
/// on whichever thread reads its client.
pub trait CliCommand: Send + Sync {
    /// The command's output and exit code for `call`. A failure the command reports is an answer too: its text on
    /// `stderr` and its exit code.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer;
}
