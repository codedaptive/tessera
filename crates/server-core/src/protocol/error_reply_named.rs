//! A JSON-RPC error reply that names the error's class.

use super::ErrorCode;
use serde_json::{json, Value};

/// `{"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message, "data": {"errorName": error_name}}}`.
/// As the fork's relay: the class name rides in `data` so a client tells one failure from another by name
/// (a CLI retries a `LockUnavailableError`) without reading the message.
pub fn error_reply_named(id: Value, code: ErrorCode, message: &str, error_name: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code as i64, "message": message, "data": {"errorName": error_name}},
    })
}
