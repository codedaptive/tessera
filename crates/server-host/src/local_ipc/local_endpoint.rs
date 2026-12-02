//! `local_endpoint`: where a local connection leads.

use super::LocalStream;

/// The path of the socket `stream` is connected to: None for the server's end, whose peer has no path.
#[cfg(unix)]
pub fn local_endpoint(stream: &LocalStream) -> Option<String> {
    stream
        .peer_addr()
        .ok()
        .and_then(|addr| addr.as_pathname().map(|p| p.display().to_string()))
}

/// The name of the pipe `stream` connected to: None for the server's end, which did not connect by name.
#[cfg(windows)]
pub fn local_endpoint(stream: &LocalStream) -> Option<String> {
    stream.shared.name.as_ref().map(|p| p.display().to_string())
}
