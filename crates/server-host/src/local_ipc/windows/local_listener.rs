//! `LocalListener` on Windows: the server's named pipe.

use super::PendingConnect;
use std::path::PathBuf;
use std::sync::Mutex;

/// The server end of a named pipe, with the methods of std's `UnixListener` the server calls. It keeps one
/// instance waiting for a client at a time; accepting a client hands that instance to the stream and puts a
/// new one in its place.
pub struct LocalListener {
    pub(super) name: PathBuf,
    pub(super) pending: Mutex<PendingConnect>,
}
