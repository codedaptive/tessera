//! `Session::handle_line`: one line of the wire in, at most one line out.

use ::server_core::protocol::error_reply;
use ::server_core::protocol::ErrorCode;
use super::Session;
use serde_json::Value;

impl Session {
    /// The reply to one newline-delimited JSON-RPC 2.0 line (compact JSON, no newline), or None when the
    /// line gets none. As the fork's transport: a blank line is skipped; a line that is not JSON gets a parse
    /// error and one that is not a JSON-RPC 2.0 message an invalid-request error, both with a null id; a
    /// response from the client (an id with a result or an error, no method) is not answered, since this
    /// server sends no requests of its own. A message with an `id` key is a request and its id is echoed as
    /// given; one without is a notification and is never answered.
    pub fn handle_line(&self, line: &str) -> Option<String> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }
        let Ok(message) = serde_json::from_str::<Value>(trimmed) else {
            return Some(
                error_reply(
                    Value::Null,
                    ErrorCode::ParseError,
                    "Parse error: invalid JSON",
                )
                .to_string(),
            );
        };
        let object = message.as_object();
        let is_v2 = object
            .and_then(|o| o.get("jsonrpc"))
            .is_some_and(|v| v == "2.0");
        let method = object.and_then(|o| o.get("method")).and_then(Value::as_str);
        if let (true, None, Some(o)) = (is_v2, method, object) {
            if o.contains_key("id") && (o.contains_key("result") || o.contains_key("error")) {
                return None;
            }
        }
        let (Some(o), true, Some(method)) = (object, is_v2, method) else {
            let invalid = "Invalid Request: not a valid JSON-RPC 2.0 message";
            return Some(error_reply(Value::Null, ErrorCode::InvalidRequest, invalid).to_string());
        };
        let reply = self.dispatch(method, o.get("id").cloned(), o.get("params"))?;
        Some(reply.to_string())
    }
}
