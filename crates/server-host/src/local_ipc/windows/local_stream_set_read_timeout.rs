//! `LocalStream::set_read_timeout` on Windows.

use super::LocalStream;
use std::io;
use std::sync::atomic::Ordering;
use std::time::Duration;

impl LocalStream {
    /// Bounds every later read of this stream and its clones by `timeout` (None: no bound), as SO_RCVTIMEO
    /// does; a read that runs out is WouldBlock. A zero timeout is InvalidInput, as std's. Below a millisecond
    /// rounds up to one.
    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        let ms = match timeout {
            None => 0,
            Some(timeout) if timeout.is_zero() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "cannot set a 0 duration timeout",
                ))
            }
            Some(timeout) => u64::try_from(timeout.as_millis())
                .unwrap_or(u64::MAX)
                .max(1),
        };
        self.shared.read_timeout_ms.store(ms, Ordering::SeqCst);
        Ok(())
    }
}
