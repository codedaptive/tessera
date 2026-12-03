//! The outcome of one reply on the codegraph CLI's control connection to the machine server.

use super::ControlFailure;
use ::server_core::protocol::NOT_INITIALIZED;
use serde_json::Value;

/// A reply's `result` (null when it has none), or its error: `NotInitialized` when `data.errorName` is
/// `NOT_INITIALIZED`, else `Failed` with the error's message.
pub(super) fn reply_outcome(mut reply: Value) -> Result<Value, ControlFailure> {
    let Some(error) = reply.get("error") else {
        return Ok(reply["result"].take());
    };
    if error["data"]["errorName"] == NOT_INITIALIZED {
        return Err(ControlFailure::NotInitialized);
    }
    Err(ControlFailure::Failed(error["message"].as_str().unwrap_or_default().to_string()))
}
