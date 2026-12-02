//! `LocalStream::set_nonblocking` on Windows.

use super::LocalStream;
use std::io;

impl LocalStream {
    /// Does nothing: a pipe stream is never nonblocking. The server calls it on unix only to clear the flag an
    /// accepted socket inherits from its listener on macOS, which an accepted pipe never has.
    pub fn set_nonblocking(&self, _nonblocking: bool) -> io::Result<()> {
        Ok(())
    }
}
