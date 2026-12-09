//! The trait a CLI-only command implements to be answered by the server.

use super::{CliCommandAnswer, CliCommandCall, CliCommandRequest};
use std::path::PathBuf;

/// One CLI-only command (server spec rule 39, third bullet): the server computes its whole output and exit code,
/// with the command's own renderers, and the CLI prints them. Registered in the `ToolRegistry` by name
/// (`register_cli_command`); never an MCP tool, never in `tools/list`. `Send + Sync` because a session is served
/// on whichever thread reads its client.
pub trait CliCommand: Send + Sync {
    /// The command's output and exit code for `call`. A failure the command reports is an answer too: its text on
    /// `stderr` and its exit code.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer;

    /// True for a command that picks its own index from the request, as `prompt-hook`'s front-load plan does (server
    /// spec rule 39: each command answers from the index it picks today). The server then skips its own root pick and
    /// answers no `NOT_INITIALIZED`; the root is `own_index_root`'s.
    fn picks_its_own_index(&self) -> bool {
        false
    }

    /// For a command that picks its own index, the root it picks for `request`, or `None` when it picks none. The
    /// server treats a picked root as a root it picked itself (rule 39): the call's `index_root`, and, when the
    /// request's data folder there is the server's own, held by the builder under that root's repository anchor;
    /// with none, nothing is held and `index_root` is the request's `start`. Not asked of a command that does not
    /// pick its own index.
    fn own_index_root(&self, _request: &CliCommandRequest) -> Option<PathBuf> {
        None
    }
}
