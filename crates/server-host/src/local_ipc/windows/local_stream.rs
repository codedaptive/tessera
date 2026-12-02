//! `LocalStream` on Windows: one end of a named pipe connection.

use super::PipeShared;
use std::sync::Arc;

/// One end of a named pipe connection, with the methods of std's `UnixStream` the server and its clients call.
/// Clones share one handle (`try_clone`).
#[derive(Debug)]
pub struct LocalStream {
    pub(in crate::local_ipc) shared: Arc<PipeShared>,
}
