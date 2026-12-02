//! One connection to the machine server, from hello to close.

use super::forward_client_lines::forward_client_lines;
use super::{read_client_hello, session_for_peers, ClientPeers};
use crate::engine::Engine;
use crate::local_ipc::LocalStream;
use crate::maintenance::wall_clock_ms;
use crate::protocol::serve_lines;
use std::io::{BufReader, Cursor, Read, Write};
use std::net::Shutdown;
use std::sync::Arc;
use std::time::Duration;

/// How long a connection waits for the optional client hello before serving without one, as the fork.
const CLIENT_HELLO_TIMEOUT: Duration = Duration::from_secs(3);

/// Serves one client on `stream` until it closes: sends `hello_line` (the server hello, so the client can check
/// the version before it sends anything else), reads the optional client hello, then serves the session
/// `session_for_peers` makes from `engine`, starting with any bytes read while looking for a hello. The hello
/// (None without one) is passed to `on_peers` before the session starts, so the server knows whose it is.
/// Shared activity (`engine.last_call`) is stamped once after the hello wait if the client sent anything (a hello,
/// or the first bytes of a request), so a connection that only opens and closes is not activity. Then it is
/// stamped when `forward_client_lines` reads each complete line (or final unterminated line at EOF) on its own
/// thread, so a line can count while a call runs rather than waiting for the session to read it.
/// Replies are never stamped: they are the server's output, not client activity. When the session ends, for any
/// reason, the stream is shut down and the reader thread joined, so no reader is left stamping lines nobody
/// answers. Returns when the client closes the connection (or the server shuts it down) and the first I/O error
/// otherwise.
pub fn serve_connection(
    stream: LocalStream,
    engine: Arc<Engine>,
    hello_line: &str,
    process_tools: Option<&str>,
    on_peers: &dyn Fn(Option<&ClientPeers>),
) -> std::io::Result<()> {
    let mut writer = stream.try_clone()?;
    writer.write_all(hello_line.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    let closer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let (peers, put_back) = read_client_hello(&mut reader, CLIENT_HELLO_TIMEOUT);
    if peers.is_some() || !put_back.is_empty() {
        engine.last_call.touch(wall_clock_ms());
    }
    on_peers(peers.as_ref());
    let (input, forwarder) = forward_client_lines(
        BufReader::new(Cursor::new(put_back).chain(reader)),
        engine.last_call.clone(),
        Arc::new(wall_clock_ms),
    );
    let session = session_for_peers(peers.as_ref(), engine, process_tools);
    let served = serve_lines(&session, input, writer);
    // Shutdown wakes a reader blocked on the socket before joining it. The client may have closed the stream
    // already; shutdown errors and reader panics do not replace the session's result.
    let _ = closer.shutdown(Shutdown::Both);
    let _ = forwarder.join();
    served
}
