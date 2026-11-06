//! The proxy between one MCP client and the machine server.

use super::LinkState;
use crate::server::protocol::Session;
use std::io::Write;
use std::sync::{Condvar, Mutex};
use std::thread::JoinHandle;

/// One client's proxy (spec item 2, the fork's local-handshake proxy): it answers the handshake and the
/// listings itself, forwards everything else to the machine server, writes the server's replies back, and
/// serves calls in-process with `fallback` (a session of this process with the same anchor, focus and
/// allowlist) while no server can be reached. Driven by `run_proxy`.
pub struct ProxyLink {
    pub(super) state: Mutex<LinkState>,
    /// Signalled whenever the link leaves `Ready` or the client goes, for `wait_while_attached`.
    pub(super) changed: Condvar,
    /// The client's stdout. Replies come from the client loop, the server reader and the fallback, one whole
    /// line at a time under this lock.
    pub(super) out: Mutex<Box<dyn Write + Send>>,
    pub(super) fallback: Session,
    /// The thread that serves queued lines in-process (`serve_offline`), one at a time in queue order;
    /// `close` waits for it to finish what was queued.
    pub(super) offline_worker: Mutex<Option<JoinHandle<()>>>,
}
