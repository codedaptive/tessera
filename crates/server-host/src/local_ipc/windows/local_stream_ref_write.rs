//! `Write` for `&LocalStream` on Windows, as std's `UnixStream` has.
//!
//! Uses `unsafe` once: `WriteFile`, begun inside `overlapped_io`.

use super::{overlapped_io, LocalStream};
use std::io::{self, Write};
use std::os::windows::io::AsRawHandle;
use std::ptr::null_mut;
use std::sync::atomic::Ordering;
use windows_sys::Win32::Storage::FileSystem::WriteFile;
use windows_sys::Win32::System::Threading::INFINITE;

impl Write for &LocalStream {
    /// Writes to the peer, waiting until the pipe takes the bytes. BrokenPipe once this side is shut for
    /// writing; a peer that has gone (ERROR_NO_DATA, ERROR_BROKEN_PIPE) is BrokenPipe too, as std maps those
    /// codes.
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let shared = &*self.shared;
        if shared.shut_write.load(Ordering::SeqCst) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let handle = shared.handle.as_raw_handle();
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        // SAFETY: buf is valid for len bytes and outlives the operation, which overlapped_io waits out.
        let written = overlapped_io(handle, INFINITE, |ov| unsafe {
            WriteFile(handle, buf.as_ptr(), len, null_mut(), ov)
        })?;
        Ok(written as usize)
    }

    /// A pipe has no user-space buffer to flush.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
