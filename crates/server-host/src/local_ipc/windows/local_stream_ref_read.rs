//! `Read` for `&LocalStream` on Windows, as std's `UnixStream` has.
//!
//! Uses `unsafe` once, in the call that begins the read inside `overlapped_io`: `ReadFile`, then, when a shutdown
//! for reading came in meanwhile, `CancelIoEx` with the thread's last error kept around it.

use super::{os_error_is, overlapped_io, LocalStream};
use std::io::{self, Read};
use std::os::windows::io::AsRawHandle;
use std::ptr::null_mut;
use std::sync::atomic::Ordering;
use windows_sys::Win32::Foundation::{
    GetLastError, SetLastError, ERROR_BROKEN_PIPE, ERROR_OPERATION_ABORTED, ERROR_PIPE_NOT_CONNECTED,
};
use windows_sys::Win32::Storage::FileSystem::ReadFile;
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::System::IO::CancelIoEx;

impl Read for &LocalStream {
    /// Reads what the peer wrote, waiting at most the read timeout (`set_read_timeout`; WouldBlock when it runs
    /// out). End of stream (Ok(0)) once this side is shut for reading, once the peer has closed its end or
    /// the server has disconnected the pipe, and for a read a shutdown cancelled. A shutdown that lands after
    /// the first check but before `ReadFile` has begun finds no read to cancel, so the read looks again once it
    /// has begun and cancels itself: whichever side stores or loads `shut_read` second does the cancel.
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
        // SAFETY: buf is valid for len bytes and outlives the operation, which overlapped_io waits out; ov is the
        // operation just begun on the live handle, and cancelling a finished one is a no-op. overlapped_io reads
        // the thread's last error after this call, so it is restored after the cancel.
        let read = overlapped_io(handle, timeout, |ov| unsafe {
            let started = ReadFile(handle, buf.as_mut_ptr(), len, null_mut(), ov);
            if shared.shut_read.load(Ordering::SeqCst) {
                let error = GetLastError();
                CancelIoEx(handle, ov);
                SetLastError(error);
            }
            started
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
