//! `LocalListener`: the server's end that accepts local connections.

/// The listener of the server's local connection: a Unix socket listener on unix, a named pipe server on
/// Windows (fork src/mcp/daemon-paths.ts:108-114).
#[cfg(unix)]
pub type LocalListener = std::os::unix::net::UnixListener;

#[cfg(windows)]
pub use super::windows::LocalListener;
