//! `BuilderReply`: the builder's answer to one request (the fork's `BuilderReply`).

use serde::{Deserialize, Serialize};

/// `{ "id", "ok": true, "result" }` or `{ "id", "ok": false, "error", "errorName" }`, the fork's two shapes in one
/// type. `result` is absent for a request whose answer is nothing (`caughtUp`, `release`, `fence`, `drain`,
/// `unfence`). `error_name` is the fork's error class name, which its client turns back into the error:
/// `LockUnavailableError` when another writer holds the index, `NotHeldError` for a root the builder does not hold
/// (S-139), `Error` for any other failure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderReply {
    pub id: u64,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_name: Option<String>,
}
