//! `StampEachLine` routes reads through its activity-stamping buffer interface.

use super::stamp_each_line::StampEachLine;
use std::io::{BufRead, Read};

impl<R: BufRead> Read for StampEachLine<R> {
    fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        let count = Read::read(&mut self.fill_buf()?, output)?;
        self.consume(count);
        Ok(count)
    }
}
