//! Writing one client line to the attached server.

use super::{LinkState, LinkStatus};
use serde_json::Value;
use std::io::Write;

/// Writes `line` to the server `state` is attached to, remembering a request other than `initialize` until
/// its answer comes back (`inflight`), so it can be re-served in-process if the server goes away first. A
/// write that fails is left to the server reader, which sees the same broken connection. Nothing is written
/// unless the link is `Ready`.
pub(super) fn link_send(state: &mut LinkState, line: String) {
    if let Ok(message) = serde_json::from_str::<Value>(&line) {
        let is_request = message
            .get("method")
            .and_then(Value::as_str)
            .is_some_and(|m| m != "initialize");
        if let (true, Some(id)) = (is_request, message.get("id")) {
            state.inflight.push((id.clone(), line.clone()));
        }
    }
    if let LinkStatus::Ready(stream) = &mut state.status {
        let _ = stream
            .write_all(line.as_bytes())
            .and_then(|_| stream.write_all(b"\n"));
    }
}
