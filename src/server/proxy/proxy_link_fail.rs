//! `ProxyLink::fail`: no server, from now on.

use super::{LinkStatus, ProxyLink};

impl ProxyLink {
    /// Marks the link failed, says so on stderr with `why`, and serves in-process every client line that was
    /// waiting for the server or sent to it and not answered, so the client gets a reply to each. Called when
    /// no server could be reached, and when an attached server's connection ends; a proxy that is closing
    /// (its client has gone) does nothing more.
    pub fn fail(&self, why: &str) {
        let lines = {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if matches!(state.status, LinkStatus::Failed) {
                return;
            }
            state.status = LinkStatus::Failed;
            self.changed.notify_all();
            let mut lines = std::mem::take(&mut state.pending);
            lines.extend(
                std::mem::take(&mut state.inflight)
                    .into_iter()
                    .map(|(_, l)| l),
            );
            lines
        };
        eprintln!("[CodeGraph MCP] {why}");
        for line in lines {
            self.serve_offline(&line);
        }
    }
}
