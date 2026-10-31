//! The one connection a botLink operation uses.

use serde_json::Value;

/// How one botLink operation reaches the server. `connect_bot_transport` makes one on the machine server's
/// socket; tests make one from a closure with canned replies, so every operation is tested without a server.
pub struct BotTransport {
    /// What carries the frames, reported by `ping`: `socket`, the machine server's Unix socket.
    pub kind: String,
    /// The socket path, reported by `ping`; None (and left out of `ping`) when it cannot be named.
    pub endpoint: Option<String>,
    /// The server's release, reported by `ping` as `build`; None (and left out) when unknown.
    pub build: Option<String>,
    /// Sends one JSON-RPC frame (one line, no newline) and returns the server's reply. `last` says no frame
    /// follows on this connection: the sending side is closed after it, so a frame the server does not answer
    /// (a notification) gives `Ok(None)` at once instead of a wait. A failure is the error to report.
    #[allow(clippy::type_complexity)]
    pub send: Box<dyn FnMut(&str, bool) -> Result<Option<Value>, String>>,
}
