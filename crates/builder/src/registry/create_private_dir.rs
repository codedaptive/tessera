//! Creating a registry folder; on unix only its owner can enter it.

use std::io;
use std::path::Path;

/// Creates `dir` and any missing parents; a folder already there is fine. On unix each folder it creates gets mode
/// 0700.
#[cfg(unix)]
pub(super) fn create_private_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)
}

/// Creates `dir` and any missing parents; a folder already there is fine. Windows has no mode bits (the fork's Node
/// `mkdir` mode is ignored there too), so the folders get default permissions and the state folder's own access
/// list applies.
#[cfg(not(unix))]
pub(super) fn create_private_dir(dir: &Path) -> io::Result<()> {
    std::fs::DirBuilder::new().recursive(true).create(dir)
}
