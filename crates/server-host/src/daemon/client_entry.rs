//! One connection the server is serving.

use super::ClientPeers;
use crate::local_ipc::LocalStream;

/// A served connection, as the server keeps it: a handle to its stream (so `stop` and the dead-client sweep can
/// close it, which ends its session) and the client's hello once it has been read (None before, and for a
/// client that sent none: the sweep leaves those to the socket's own close).
pub struct ClientEntry {
    pub stream: LocalStream,
    pub peers: Option<ClientPeers>,
}
