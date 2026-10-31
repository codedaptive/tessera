//! `ProxyLink::fail`: no server, from now on.

use super::{LinkStatus, ProxyLink};

impl ProxyLink {
    /// Marks the link failed, says so on stderr with `why`, and queues for in-process service every client
    /// line that was waiting for the server or sent to it and not answered, so the client gets a reply to
    /// each. They are queued under the lock, before any line routed after the failure, so the in-process
    /// replies keep the client's order (the proxy's own local answers, such as the listings, are not queued).
    /// Called when no server could be reached, and when an attached server's connection ends;
    /// a link already failed (or closed) does nothing more.
    pub fn fail(&self, why: &str) {
        {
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
            for line in lines {
                let _ = state.offline.send(line);
            }
        }
        eprintln!("[CodeGraph MCP] {why}");
    }
}
