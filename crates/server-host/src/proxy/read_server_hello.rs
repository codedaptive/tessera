//! Reading the server's hello.

use crate::daemon::ServerHello;
use crate::daemon::MAX_HELLO_LINE_BYTES;
use crate::local_ipc::LocalStream;
use std::io::Read;
use std::time::Duration;

/// The server hello on `stream`, or None when none arrives within `timeout` per read, the line is not one
/// (not JSON, or missing `ccting` or `pid`, as a 0.1 server's hello is: it says `codegraph`), or it runs past
/// `MAX_HELLO_LINE_BYTES`. Read a byte at a time, so nothing after the newline is taken from the stream: the
/// session's replies follow it. A healthy server sends its hello the moment it accepts; one whose accept loop is
/// wedged accepts at the OS level and never does, which is what the timeout is for (the fork's is 3 s).
pub fn read_server_hello(stream: &mut LocalStream, timeout: Duration) -> Option<ServerHello> {
    // macOS refuses the option on a socket whose peer has already closed; the read then ends at once anyway.
    let _ = stream.set_read_timeout(Some(timeout));
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    let found = loop {
        match stream.read(&mut byte) {
            Ok(1) if byte[0] == b'\n' => break true,
            Ok(1) if line.len() < MAX_HELLO_LINE_BYTES => line.push(byte[0]),
            _ => break false,
        }
    };
    let _ = stream.set_read_timeout(None);
    if !found {
        return None;
    }
    serde_json::from_slice(&line).ok()
}
