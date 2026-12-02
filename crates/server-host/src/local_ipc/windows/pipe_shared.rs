//! `PipeShared`: the state every clone of one pipe stream shares.

use std::os::windows::io::OwnedHandle;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};

/// One open pipe end and what its streams have done to it. Shared, like a socket's descriptor and its
/// SO_RCVTIMEO, so a shutdown or a read timeout set through one clone holds for all of them.
#[derive(Debug)]
pub(in crate::local_ipc) struct PipeShared {
    pub(super) handle: OwnedHandle,
    /// The server's end of a connection, which `shutdown(Both)` disconnects.
    pub(super) server_end: bool,
    /// The pipe the client end connected to; None for the server's end.
    pub(in crate::local_ipc) name: Option<PathBuf>,
    /// Reads return end of stream once set.
    pub(super) shut_read: AtomicBool,
    /// Writes fail with BrokenPipe once set.
    pub(super) shut_write: AtomicBool,
    /// The read timeout in milliseconds; 0 is none.
    pub(super) read_timeout_ms: AtomicU64,
}

impl PipeShared {
    /// A fresh, open pipe end with no timeout.
    pub(super) fn new(handle: OwnedHandle, server_end: bool, name: Option<PathBuf>) -> PipeShared {
        PipeShared {
            handle,
            server_end,
            name,
            shut_read: AtomicBool::new(false),
            shut_write: AtomicBool::new(false),
            read_timeout_ms: AtomicU64::new(0),
        }
    }
}
