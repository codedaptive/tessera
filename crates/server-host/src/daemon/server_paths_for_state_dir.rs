//! `ServerPaths::for_state_dir`.

use super::{state_dir_identity, ServerPaths};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Longest `<state>/server.sock` tried. Unix socket paths have a hard limit (104 bytes on macOS, 108 on Linux);
/// the fork keeps the same margin below it.
const SOCKET_PATH_LIMIT: usize = 100;

impl ServerPaths {
    /// The paths of the server of the existing state dir `dir` (None while it does not exist: it has no
    /// identity, so no server can serve it). The sockets are tried in order by the server when it binds and by
    /// a launcher when it connects, so both converge without coordination, as the fork's
    /// `getServerSocketCandidates`: `<state>/server.sock` first unless its path is too long, then
    /// `<tmp>/codegraph-server-<hash>.sock`, the hash of the state dir's identity, for a state dir whose
    /// filesystem cannot hold a socket (FAT, some network mounts).
    pub fn for_state_dir(dir: &Path) -> Option<ServerPaths> {
        let state_id = state_dir_identity(dir)?;
        let digest = Sha256::digest(state_id.as_bytes());
        let hash: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
        let tmp = std::env::temp_dir().join(format!("codegraph-server-{hash}.sock"));
        let in_state = dir.join("server.sock");
        let sockets: Vec<PathBuf> = if in_state.as_os_str().len() > SOCKET_PATH_LIMIT {
            vec![tmp]
        } else {
            vec![in_state, tmp]
        };
        Some(ServerPaths {
            state_dir: dir.to_path_buf(),
            state_id,
            pid_file: dir.join("server.pid"),
            log_file: dir.join("server.log"),
            http_port_file: dir.join("http-port"),
            sockets,
        })
    }
}
