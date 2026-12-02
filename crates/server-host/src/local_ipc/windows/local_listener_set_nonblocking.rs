//! `LocalListener::set_nonblocking` on Windows.

use super::LocalListener;
use std::io;

impl LocalListener {
    /// Does nothing: `accept` never blocks on a pipe listener. The server calls it on unix to make its socket
    /// listener's accept nonblocking.
    pub fn set_nonblocking(&self, _nonblocking: bool) -> io::Result<()> {
        Ok(())
    }
}
