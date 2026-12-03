//! Asking the machine server to answer one CLI-only command.

use super::control_request::control_request;
use super::ControlFailure;
use ::server_core::protocol::{CliCommandAnswer, CliCommandRequest};
use std::path::Path;

/// The id of the one request it sends.
const COMMAND_ID: &str = "cliCommand";

/// The failure when the reply's `result` is not a command answer.
const NOT_A_COMMAND_ANSWER: &str = "the CodeGraph server's answer is not a command answer";

/// The output and exit code the machine server of `state_dir` computes for `request` (`control_request`, which
/// reaches or starts it): one `codegraph/cliCommand` request. Err is `control_request`'s, or
/// `Failed(NOT_A_COMMAND_ANSWER)`.
pub fn ask_cli_command(state_dir: &Path, request: &CliCommandRequest) -> Result<CliCommandAnswer, ControlFailure> {
    let params = serde_json::to_value(request).map_err(|e| ControlFailure::Failed(e.to_string()))?;
    let result = control_request(state_dir, "codegraph/cliCommand", COMMAND_ID, params)?;
    serde_json::from_value(result).map_err(|_| ControlFailure::Failed(NOT_A_COMMAND_ANSWER.to_string()))
}
