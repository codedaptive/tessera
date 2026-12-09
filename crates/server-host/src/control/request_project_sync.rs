//! Asking the machine server's builder to sync one worktree.

use super::control_request::control_request;
use super::ControlFailure;
use ::builder::SyncAnswer;
use serde_json::{json, Value};
use std::path::Path;

/// The failure when the server routed the sync but its `sync` is missing or is not a `SyncAnswer`.
const NOT_AN_ANSWER: &str = "the CodeGraph server's sync reply is not a sync answer";

/// The builder's `SyncAnswer` for `root` from the machine server of `state_dir` (`control_request`, which reaches or
/// starts it, its notices on stderr when `print_notices`): one `codegraph/indexWrite` `{op: "sync", root}` request;
/// the sync itself has no timeout. Err is `control_request`'s (the server's error message, such as a held writer
/// lock, is `Failed`), or `answer_of`'s for the reply's result.
pub fn request_project_sync(state_dir: &Path, root: &Path, print_notices: bool) -> Result<SyncAnswer, ControlFailure> {
    let params = json!({"op": "sync", "root": root});
    answer_of(control_request(state_dir, "codegraph/indexWrite", "sync", params, print_notices)?)
}

/// What one sync reply's `result` means: `routed: true` with a `sync` that is a `SyncAnswer` is that answer;
/// `routed: false` is `Failed` with its `reason`; anything else is `Failed(NOT_AN_ANSWER)`.
pub(super) fn answer_of(mut result: Value) -> Result<SyncAnswer, ControlFailure> {
    if result["routed"] == json!(false) {
        return Err(ControlFailure::Failed(result["reason"].as_str().unwrap_or_default().to_string()));
    }
    let routed = result["routed"] == json!(true);
    let sync = result.get_mut("result").and_then(|inner| inner.get_mut("sync")).filter(|_| routed).map(Value::take);
    sync.and_then(|sync| serde_json::from_value(sync).ok())
        .ok_or_else(|| ControlFailure::Failed(NOT_AN_ANSWER.to_string()))
}
