//! The line a server sends first on every connection.

use serde::{Deserialize, Serialize};

/// The server's hello, shaped as the fork's `DaemonHello` with Ting's key `ccting` (spec rule 0): its
/// version, which a launcher must match exactly before it pipes anything through, its pid, the socket it
/// listens on, and the hello's own shape version (`protocol`, 1). A reader needs only `ccting` and `pid`; the
/// other two default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerHello {
    pub ccting: String,
    pub pid: u32,
    #[serde(default)]
    pub socket_path: String,
    #[serde(default)]
    pub protocol: u32,
}
