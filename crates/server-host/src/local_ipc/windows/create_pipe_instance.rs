//! `create_pipe_instance`: one server instance of the listener's pipe.
//!
//! Uses `unsafe` twice: `CreateNamedPipeW`, and taking ownership of the handle it returns.

use super::wide_name;
use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::null;
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX,
};
use windows_sys::Win32::System::Pipes::{
    CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};

/// Each direction's buffer size the pipe asks the system for.
const PIPE_BUFFER_BYTES: u32 = 65536;

/// A new instance of pipe `name`, duplex byte stream with overlapped I/O, local clients only, and the default
/// security descriptor, as the fork's Node server makes. `first` makes it fail when any instance of the name
/// exists already, so a listener never shares its name with another server's.
pub(super) fn create_pipe_instance(name: &Path, first: bool) -> io::Result<OwnedHandle> {
    let wide = wide_name(name);
    let first_flag = if first {
        FILE_FLAG_FIRST_PIPE_INSTANCE
    } else {
        0
    };
    // SAFETY: wide is NUL-terminated UTF-16 that outlives the call; null security attributes are allowed.
    let handle = unsafe {
        CreateNamedPipeW(
            wide.as_ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | first_flag,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            null(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: handle is a fresh, valid handle nothing else owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}
