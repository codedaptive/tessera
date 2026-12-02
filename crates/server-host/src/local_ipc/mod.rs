//! The server's local connection: a Unix socket on unix and a named pipe on Windows (fork
//! src/mcp/daemon-paths.ts:108-114). On unix the names are aliases of std's Unix socket types; on Windows they
//! are the named pipe types in `windows`, with the same methods the server and its clients call.

mod local_endpoint;
mod local_listener;
mod local_stream;
mod pipe_name;
#[cfg(windows)]
mod windows;
pub use local_endpoint::local_endpoint;
pub use local_listener::LocalListener;
pub use local_stream::LocalStream;
pub use pipe_name::pipe_name;
#[cfg(test)]
mod local_endpoint_tests;
#[cfg(test)]
mod pipe_name_tests;
