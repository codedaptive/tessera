//! Reply flushes also cover client lines queued while the request was being served.

use super::stamp_each_reply::StampEachReply;
use std::io::Write;

impl<W: Write> Write for StampEachReply<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.inner.write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.last_call.touch((self.clock)());
        self.inner.flush()
    }
}
