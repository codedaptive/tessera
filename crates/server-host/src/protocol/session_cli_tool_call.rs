//! `Session::cli_tool_call`: the `codegraph/cliToolCall` request.

use super::Session;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::protocol::ErrorCode;
use serde_json::Value;
use std::path::Path;

impl Session {
    /// The `result` of `codegraph/cliToolCall {name, arguments, launchDir, indexRoot}`, or the error to reply
    /// with: a CLI command's tool call, for the index the command picked (server spec rule 39,
    /// fourth bullet). A session that is not the codegraph CLI's control connection is refused first, invalid
    /// request ("codegraph/cliToolCall is only for the codegraph CLI"), before any param is read. Then each of
    /// `launchDir` and `indexRoot`, in that order, is invalid params when missing, not a string or blank
    /// ("Missing launchDir") or not absolute ("The launchDir must be an absolute path: <v>"). A control session
    /// has no anchor, so the call is guarded by the anchor of `launchDir`; `indexRoot` goes to the seed gate
    /// and into the tool's `SessionCall` (`cli_index_root`), in place of the server's own selection. The rest
    /// is `tools_call`'s.
    pub(super) fn cli_tool_call(&self, params: Option<&Value>) -> Result<Value, (ErrorCode, String)> {
        if !self.control_client {
            let message = "codegraph/cliToolCall is only for the codegraph CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message));
        }
        let launch_dir = absolute_param(params, "launchDir")?;
        let index_root = absolute_param(params, "indexRoot")?;
        let anchor = resolve_repo_anchor(launch_dir);
        self.tools_call(params, Some(&anchor), Some(index_root))
    }
}

/// The absolute path in `params[key]`, or the invalid-params error naming `key`.
fn absolute_param<'a>(params: Option<&'a Value>, key: &str) -> Result<&'a Path, (ErrorCode, String)> {
    let value = match params.and_then(|p| p.get(key)).and_then(Value::as_str) {
        Some(value) if !value.trim().is_empty() => value,
        _ => return Err((ErrorCode::InvalidParams, format!("Missing {key}"))),
    };
    if !Path::new(value).is_absolute() {
        return Err((ErrorCode::InvalidParams, format!("The {key} must be an absolute path: {value}")));
    }
    Ok(Path::new(value))
}
