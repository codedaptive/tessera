//! What one machine-server sync reply's `result` means to the CLI.

use super::ControlFailure;
use ::builder::SyncAnswer;
use serde_json::{json, Value};

/// The failure when the server routed the sync but its `sync` is missing or is not a `SyncAnswer`.
const NOT_AN_ANSWER: &str = "the CodeGraph server's sync reply is not a sync answer";

/// What one sync reply's `result` means: `routed: true` with a `sync` that is a `SyncAnswer` is that answer;
/// `routed: false` is `Failed` with its `reason`; anything else is `Failed(NOT_AN_ANSWER)`.
pub(super) fn sync_reply_answer(mut result: Value) -> Result<SyncAnswer, ControlFailure> {
    if result["routed"] == json!(false) {
        return Err(ControlFailure::Failed(result["reason"].as_str().unwrap_or_default().to_string()));
    }
    let routed = result["routed"] == json!(true);
    let sync = result.get_mut("result").and_then(|inner| inner.get_mut("sync")).filter(|_| routed).map(Value::take);
    sync.and_then(|sync| serde_json::from_value(sync).ok())
        .ok_or_else(|| ControlFailure::Failed(NOT_AN_ANSWER.to_string()))
}
