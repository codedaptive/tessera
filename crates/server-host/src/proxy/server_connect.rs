//! What one attempt to reach the machine server found.

use std::os::unix::net::UnixStream;

/// The outcome of `connect_with_hello` and `connect_with_hello_line`.
#[derive(Debug)]
pub enum ServerConnect {
    /// A server of this version answered; its hello is read and the client hello sent, so the stream is ready
    /// for JSON-RPC.
    Connected(UnixStream),
    /// A server of an older release answered (its version named here): the launcher's to replace.
    OlderVersion(String),
    /// A server of another version, not older, answered (named here). Definitive: the launcher serves
    /// in-process and never pipes through it.
    OtherVersion(String),
    /// Nothing answered with a hello: no socket, a refused connection, or no hello in time.
    Unreachable,
}
