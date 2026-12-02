//! `Read` and `Write` for `LocalStream` on Windows, for the stream and for a shared reference to it, as std's
//! `UnixStream` has.
//!
//! Uses `unsafe` twice: `ReadFile` and `WriteFile`, each begun inside `overlapped_io`.

use super::{os_error_is, overlapped_io, LocalStream};
use std::io::{self, Read, Write};
use std::os::windows::io::AsRawHandle;
use std::ptr::null_mut;
use std::sync::atomic::Ordering;
use windows_sys::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_OPERATION_ABORTED, ERROR_PIPE_NOT_CONNECTED,
};
use windows_sys::Win32::Storage::FileSystem::{ReadFile, WriteFile};
use windows_sys::Win32::System::Threading::INFINITE;

impl Read for &LocalStream {
    /// Reads what the peer wrote, waiting at most the read timeout (`set_read_timeout`; WouldBlock when it runs
    /// out). End of stream (Ok(0)) once this side is shut for reading, once the peer has closed its end or
    /// the server has disconnected the pipe, and for a read a shutdown cancelled.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let shared = &*self.shared;
        if shared.shut_read.load(Ordering::SeqCst) {
            return Ok(0);
        }
        let timeout = match shared.read_timeout_ms.load(Ordering::SeqCst) {
            0 => INFINITE,
            ms => u32::try_from(ms).map_or(INFINITE - 1, |ms| ms.min(INFINITE - 1)),
        };
        let handle = shared.handle.as_raw_handle();
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        // SAFETY: buf is valid for len bytes and outlives the operation, which overlapped_io waits out.
        let read = overlapped_io(handle, timeout, |ov| unsafe {
            ReadFile(handle, buf.as_mut_ptr(), len, null_mut(), ov)
        });
        match read {
            Ok(n) => Ok(n as usize),
            Err(error)
                if os_error_is(&error, ERROR_BROKEN_PIPE)
                    || os_error_is(&error, ERROR_PIPE_NOT_CONNECTED)
                    || (os_error_is(&error, ERROR_OPERATION_ABORTED)
                        && shared.shut_read.load(Ordering::SeqCst)) =>
            {
                Ok(0)
            }
            Err(error) => Err(error),
        }
    }
}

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

impl Read for LocalStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self).read(buf)
    }
}

impl Write for LocalStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
}
