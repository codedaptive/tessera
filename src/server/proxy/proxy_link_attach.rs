//! `ProxyLink::attach`: the server answered.

use super::{link_send, LinkStatus, ProxyLink};
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::sync::Arc;

impl ProxyLink {
    /// Attaches the proxy to the server on `stream` (hello exchanged): the client lines kept while connecting
    /// are sent in order, then a reader thread passes every server line to the client, except the reply to the
    /// forwarded `initialize`, and settles the requests it answers. When the server closes the connection
    /// (it stopped, or crashed) the proxy does not end: `fail` serves the session in-process from then on.
    pub fn attach(self: &Arc<Self>, stream: UnixStream) {
        let Ok(reader) = stream.try_clone() else {
            self.fail("Shared daemon unavailable; serving this session in-process (degraded).");
            return;
        };
        {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            state.status = LinkStatus::Ready(stream);
            for line in std::mem::take(&mut state.pending) {
                link_send(&mut state, line);
            }
        }
        let link = self.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(reader).lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() || !link.settle(&line) {
                    continue;
                }
                link.write_line(&line);
            }
            link.fail(
                "Shared daemon connection lost; serving this session in-process (degraded), re-serving any \
                 in-flight requests.",
            );
        });
    }

    /// Settles the request a server reply answers; false for the reply to the forwarded `initialize`, which
    /// the client must not see twice.
    fn settle(&self, line: &str) -> bool {
        let Ok(reply) = serde_json::from_str::<Value>(line) else {
            return true;
        };
        let (Some(id), true) = (
            reply.get("id"),
            reply.get("result").or(reply.get("error")).is_some(),
        ) else {
            return true;
        };
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.inflight.retain(|(pending, _)| pending != id);
        state.init_id.as_ref() != Some(id)
    }
}
