//! `ProxyLink::route`: one client line toward the server.

use super::{link_send, LinkStatus, ProxyLink};

impl ProxyLink {
    /// Sends `line` to the server when attached (`link_send`), keeps it for later while still connecting, and
    /// serves it in-process when there is no server.
    pub(super) fn route(&self, line: String) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        match &state.status {
            LinkStatus::Connecting => state.pending.push(line),
            LinkStatus::Failed => {
                drop(state);
                self.serve_offline(&line);
            }
            LinkStatus::Ready(..) => link_send(&mut state, line),
        }
    }
}
