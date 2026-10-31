//! `ProxyLink::close`: the client has gone.

use super::{LinkStatus, ProxyLink};
use std::net::Shutdown;

impl ProxyLink {
    /// Ends the proxy's side: closing the server connection is what tells the server to drop this client's
    /// session. The link is marked failed and closed first, so the reader that sees the close re-serves
    /// nothing and no server is attached or retried after it.
    pub fn close(&self) {
        let status = {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            state.closed = true;
            self.changed.notify_all();
            std::mem::replace(&mut state.status, LinkStatus::Failed)
        };
        if let LinkStatus::Ready(stream, _) = status {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}
