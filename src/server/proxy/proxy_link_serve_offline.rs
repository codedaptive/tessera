//! `ProxyLink::serve_offline`: one client line with no server.

use super::ProxyLink;
use serde_json::{json, Value};

impl ProxyLink {
    /// Answers `line` in-process, as the fork's `serveLocally`: a `tools/call` goes through the fallback
    /// session (the same dispatch, guard and allowlist as the server's sessions), a `ping` is answered, and any
    /// other request but `initialize` (already answered) gets an internal error naming the missing server, so
    /// the client never waits for a reply that will not come. Notifications and unparsable lines get nothing.
    pub(super) fn serve_offline(&self, line: &str) {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let Some(id) = message.get("id").cloned() else {
            return;
        };
        let reply = match message.get("method").and_then(Value::as_str) {
            Some("tools/call") => self.fallback.handle_line(line),
            Some("ping") => Some(json!({"jsonrpc": "2.0", "id": id, "result": {}}).to_string()),
            Some("initialize") | None => None,
            Some(_) => Some(
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32603, "message": "CodeGraph daemon unavailable"}})
                    .to_string(),
            ),
        };
        if let Some(reply) = reply {
            self.write_line(&reply);
        }
    }
}
