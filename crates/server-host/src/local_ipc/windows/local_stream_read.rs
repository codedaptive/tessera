//! `Read` for `LocalStream` on Windows: the read of `&LocalStream`.

use super::LocalStream;
use std::io::{self, Read};

impl Read for LocalStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self).read(buf)
    }
}
