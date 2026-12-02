//! `LocalStream::shutdown` on Windows.
//!
//! Uses `unsafe` twice: `CancelIoEx`, to wake a reader, and `DisconnectNamedPipe`.

use super::LocalStream;
use std::io;
use std::net::Shutdown;
use std::os::windows::io::AsRawHandle;
use std::ptr::null;
use std::sync::atomic::Ordering;
use windows_sys::Win32::System::Pipes::DisconnectNamedPipe;
use windows_sys::Win32::System::IO::CancelIoEx;

impl LocalStream {
    /// Shuts this end of the connection, for every clone. Read: later reads are end of stream, and a read
    /// blocked in another thread is cancelled so it returns end of stream at once (cancelling every pending
    /// operation on the handle, a write included). Write: later writes are BrokenPipe; a pipe has no half-close,
    /// so the peer sees end of stream only when the last handle of this end closes. Both: both, and the server's
    /// end also disconnects the pipe, so the client reads end of stream at once; bytes the client has not read
    /// yet are discarded. Always Ok: the handle is valid for the stream's whole life, and cancelling or
    /// disconnecting a connection with nothing pending or already gone changes nothing.
    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        let shared = &*self.shared;
        let handle = shared.handle.as_raw_handle();
        if matches!(how, Shutdown::Read | Shutdown::Both) {
            shared.shut_read.store(true, Ordering::SeqCst);
            // SAFETY: handle is live; a null OVERLAPPED cancels every pending operation on it.
            unsafe { CancelIoEx(handle, null()) };
        }
        if matches!(how, Shutdown::Write | Shutdown::Both) {
            shared.shut_write.store(true, Ordering::SeqCst);
        }
        if how == Shutdown::Both && shared.server_end {
            // SAFETY: handle is the live server end of a named pipe instance.
            unsafe { DisconnectNamedPipe(handle) };
        }
        Ok(())
    }
}
