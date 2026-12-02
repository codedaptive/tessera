//! `LocalStream`: one end of the server's local connection.

/// The server's local connection: a Unix socket on unix, a named pipe on Windows (fork
/// src/mcp/daemon-paths.ts:108-114).
#[cfg(unix)]
pub type LocalStream = std::os::unix::net::UnixStream;

#[cfg(windows)]
pub use super::windows::LocalStream;
