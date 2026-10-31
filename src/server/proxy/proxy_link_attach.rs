//! `ProxyLink::attach`: the server answered.

use super::{link_send, LinkStatus, ProxyLink};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

impl ProxyLink {
    /// Attaches the proxy to the server on `stream` (hello exchanged): with `replay_init` (a server found
    /// after the session started, which has never seen this client) the client's `initialize` is sent first,
    /// its reply dropped like the first one's; then the client lines kept while connecting are sent in order,
    /// then a reader thread passes every server line to the client, except the reply to the forwarded
    /// `initialize`, and settles the requests it answers. When the server closes the connection (it stopped,
    /// or crashed) the proxy does not end: `fail` serves the session in-process from then on. A proxy whose
    /// client has gone attaches nothing and closes `stream`.
    pub fn attach(self: &Arc<Self>, stream: UnixStream, replay_init: bool) {
        let (Ok(reader), Ok(writer)) = (stream.try_clone(), stream.try_clone()) else {
            self.fail("Shared daemon unavailable; serving this session in-process (degraded).");
            return;
        };
        {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.closed {
                let _ = stream.shutdown(std::net::Shutdown::Both);
                return;
            }
            let (to_server, lines) = channel::<String>();
            std::thread::spawn(move || write_lines(writer, lines));
            state.status = LinkStatus::Ready(stream, to_server);
            if let (true, Some(init)) = (replay_init, state.init_line.clone()) {
                link_send(&mut state, init);
            }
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

/// The writer thread of an attached link: writes each queued line to the server until the link drops its
/// sender or a write fails (the reader then sees the same broken connection).
fn write_lines(mut writer: UnixStream, lines: Receiver<String>) {
    for line in lines {
        if writer
            .write_all(line.as_bytes())
            .and_then(|_| writer.write_all(b"\n"))
            .is_err()
        {
            return;
        }
    }
}
