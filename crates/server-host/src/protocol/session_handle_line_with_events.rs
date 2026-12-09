//! `Session::handle_line_with_events`: one line of the wire in, the notification lines it sends ahead of its reply
//! out to a sink, and at most one reply line out.

use ::server_core::protocol::error_reply;
use ::server_core::protocol::ErrorCode;
use super::Session;
use serde_json::Value;

impl Session {
    /// `handle_line`, handing `events` each notification line (compact JSON, no newline) the request sends before
    /// its reply, in order, all of them before it returns. Only a routed `codegraph/indexWrite` `init` or `index`
    /// sends any: its build's progress, as `codegraph/indexWriteEvent` lines.
    pub fn handle_line_with_events(&self, line: &str, events: &mut dyn FnMut(&str)) -> Option<String> {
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
        let reply = self.dispatch(method, o.get("id").cloned(), o.get("params"), events)?;
        Some(reply.to_string())
    }
}
