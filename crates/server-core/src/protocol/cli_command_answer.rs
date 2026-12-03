//! The result of the `codegraph/cliCommand` control request.

use serde::{Deserialize, Serialize};

/// What a CLI-only command prints and how it exits, computed by the server: the CLI writes `stdout` and `stderr`
/// as they are and exits with `exit_code`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCommandAnswer {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
