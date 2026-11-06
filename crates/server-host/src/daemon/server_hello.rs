//! The line a server sends first on every connection.

use serde::{Deserialize, Serialize};

/// The server's hello, as the fork's `DaemonHello` (same keys): its version, which a launcher must match
/// exactly before it pipes anything through, its pid, the socket it listens on, and the hello's own shape
/// version (`protocol`, 1). A reader needs only `codegraph` and `pid`, as the fork's; the other two default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerHello {
    pub codegraph: String,
    pub pid: u32,
    #[serde(default)]
    pub socket_path: String,
    #[serde(default)]
    pub protocol: u32,
}
