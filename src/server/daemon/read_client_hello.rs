//! Reading the optional client hello off a new connection.

use super::{parse_client_hello_line, ClientPeers, MAX_HELLO_LINE_BYTES};
use std::io::{BufRead, BufReader, Read};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// The client's peers when its first line is a client hello, else None with the bytes already read, which the
/// caller hands to the session first so a client that sends no hello (a legacy one) loses nothing. As the
/// fork's `readClientHello`: fail-safe on every path, since every connection goes through it. The wait for
/// the line is bounded by `timeout` per read, and the line by `MAX_HELLO_LINE_BYTES`; a timeout, an early close
/// or a longer line give None with whatever was read.
pub fn read_client_hello(
    reader: &mut BufReader<UnixStream>,
    timeout: Duration,
) -> (Option<ClientPeers>, Vec<u8>) {
    let _ = reader.get_ref().set_read_timeout(Some(timeout));
    let mut line = Vec::new();
    let limit = MAX_HELLO_LINE_BYTES as u64 + 1;
    // On an error the bytes read so far stay in `line`, so a timeout loses none of them.
    let read = (&mut *reader).take(limit).read_until(b'\n', &mut line);
    let _ = reader.get_ref().set_read_timeout(None);
    if read.is_ok() && line.ends_with(b"\n") {
        if let Some(peers) = parse_client_hello_line(&String::from_utf8_lossy(&line)) {
            return (Some(peers), Vec::new());
        }
    }
    (None, line)
}
