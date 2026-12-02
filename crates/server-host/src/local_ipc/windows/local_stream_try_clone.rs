//! `LocalStream::try_clone` on Windows.

use super::LocalStream;
use std::io;
use std::sync::Arc;

impl LocalStream {
    /// Another stream on the same pipe handle, as a socket clone shares its descriptor: a shutdown or a read
    /// timeout through either reaches both. Always Ok; the Result matches std's `UnixStream::try_clone`.
    pub fn try_clone(&self) -> io::Result<LocalStream> {
        Ok(LocalStream {
            shared: Arc::clone(&self.shared),
        })
    }
}
