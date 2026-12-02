//! `ListenerReadiness` for `LocalListener` on Windows.

use super::LocalListener;
use crate::daemon::{lock_ignoring_poison, ListenerReadiness};
use std::io;
use windows_sys::Win32::System::Threading::INFINITE;

impl ListenerReadiness for LocalListener {
    /// Whether a client has connected to the waiting instance within `timeout_ms` (negative: no bound, as
    /// `poll`'s).
    fn readable_within(&self, timeout_ms: i32) -> io::Result<bool> {
        lock_ignoring_poison(&self.pending)
            .connected_within(u32::try_from(timeout_ms).unwrap_or(INFINITE))
    }
}
