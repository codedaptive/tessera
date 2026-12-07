//! `Write` for `LocalStream` on Windows: the write of `&LocalStream`.

use super::LocalStream;
use std::io::{self, Write};

impl Write for LocalStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
}
