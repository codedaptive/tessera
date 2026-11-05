//! `StampEachLine` stamps even lines already buffered before the session asks for them.

use super::stamp_each_line::StampEachLine;
use std::io::BufRead;

impl<R: BufRead> BufRead for StampEachLine<R> {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        let bytes = self.inner.fill_buf()?;
        if !bytes.is_empty() {
            self.last_call.touch((self.clock)());
        }
        Ok(bytes)
    }

    fn consume(&mut self, amount: usize) {
        self.inner.consume(amount);
    }
}
