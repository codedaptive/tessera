//! The botLink address guard: a local Unix socket, never a network address.

use std::path::{Path, PathBuf};

/// The socket path a `--socket` value names, or None when it names anything but a local Unix socket. botLink
/// talks only to the Tessera server on this machine, and `--socket` names its Unix socket: an absolute path
/// (`/x/server.sock`) or `unix:` and an absolute path is accepted; every network form (`http://`, `tcp://`,
/// `host:port`, loopback included: the server's HTTP port is reached with `--http`, not `--socket`) and every
/// relative path (it would name a different socket in each working directory) is refused, so the caller exits
/// 64 before anything connects. A path with a NUL byte cannot be a socket path and is refused too.
pub fn local_socket_address(raw: &str) -> Option<PathBuf> {
    let path = raw.strip_prefix("unix:").unwrap_or(raw);
    if path.contains('\0') || !Path::new(path).is_absolute() {
        return None;
    }
    Some(PathBuf::from(path))
}
