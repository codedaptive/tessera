//! The state behind `ProxyLink`'s lock.

use serde_json::Value;
use std::os::unix::net::UnixStream;

/// Where the proxy's connection to the server stands.
pub(super) enum LinkStatus {
    /// Still finding or starting the server: client lines wait in `pending`.
    Connecting,
    /// Attached: client lines go to the server on this stream.
    Ready(UnixStream),
    /// No server (none came up, another version answered, or the connection was lost): lines are served
    /// in-process.
    Failed,
}

/// The proxy's mutable state: the link, the client lines waiting for it, the id of the client's `initialize`
/// (the server's reply to the forwarded copy is not passed on: the client already has the proxy's), and the
/// requests sent to the server and not yet answered, re-served in-process if the server goes away.
pub(super) struct LinkState {
    pub(super) status: LinkStatus,
    pub(super) pending: Vec<String>,
    pub(super) init_id: Option<Value>,
    pub(super) inflight: Vec<(Value, String)>,
}
