//! Asking the machine server to run one tool for a CLI command.

use super::control_request::control_request;
use super::ControlFailure;
use ::server_core::protocol::ToolResult;
use serde_json::{json, Map, Value};
use std::path::Path;

/// The id of the one request a call sends.
const CALL_ID: &str = "cliToolCall";

/// The failure when the reply's `result` is not a tool answer.
const NOT_A_TOOL_RESULT: &str = "the CodeGraph server's answer is not a tool result";

/// Runs the tool `name` with `arguments` on the machine server of `state_dir` (`control_request`, which reaches
/// or starts it), for a command launched in `launch_dir` that answers from the index at `index_root`: one
/// `codegraph/cliToolCall` request. Err is `control_request`'s, or `Failed(NOT_A_TOOL_RESULT)`.
pub fn call_tool(
    state_dir: &Path,
    name: &str,
    arguments: Map<String, Value>,
    launch_dir: &Path,
    index_root: &Path,
) -> Result<ToolResult, ControlFailure> {
    let params = json!({"name": name, "arguments": arguments, "launchDir": launch_dir, "indexRoot": index_root});
    let result = control_request(state_dir, "codegraph/cliToolCall", CALL_ID, params)?;
    serde_json::from_value(result).map_err(|_| ControlFailure::Failed(NOT_A_TOOL_RESULT.to_string()))
}
