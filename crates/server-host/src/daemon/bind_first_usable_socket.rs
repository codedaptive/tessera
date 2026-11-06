//! Binding the server socket.

use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

/// Binds the first of `candidates` that works and returns the listener with the path it bound, as the fork's
/// `bindFirstUsableSocket`. The caller holds the server lock, so a socket file left by a killed server is
/// removed before each attempt (otherwise the bind would fail on it forever). A bind that fails for any reason
/// but "address in use" moves on to the next candidate (a filesystem that cannot hold a socket reports a
/// different error on each system); "in use" means another server owns the path, and is returned at once, as
/// is the last candidate's error. The bound socket is made private to the user (0600).
pub fn bind_first_usable_socket(
    candidates: &[PathBuf],
) -> std::io::Result<(UnixListener, PathBuf)> {
    let mut last = std::io::Error::new(ErrorKind::NotFound, "no socket candidates to bind");
    for (i, path) in candidates.iter().enumerate() {
        let _ = std::fs::remove_file(path);
        match UnixListener::bind(path) {
            Ok(listener) => {
                let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
                return Ok((listener, path.clone()));
            }
            Err(e) if e.kind() == ErrorKind::AddrInUse => return Err(e),
            Err(e) => {
                if let Some(next) = candidates.get(i + 1) {
                    relocating(path, next, &e);
                }
                last = e;
            }
        }
    }
    Err(last)
}

fn relocating(from: &Path, to: &Path, why: &std::io::Error) {
    eprintln!(
        "[CodeGraph daemon] Socket {} unusable ({why}); relocating to {}.",
        from.display(),
        to.display()
    );
}
