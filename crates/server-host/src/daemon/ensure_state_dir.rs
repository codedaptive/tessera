//! Creating the state dir.

use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

/// Creates `dir` and any missing parents with mode 0700: the lock names the server's pid and the socket accepts
/// every request a client sends, so the directory is private to the user. An existing directory keeps the mode
/// its owner gave it (the mode applies only to directories created here, and the umask can only narrow it).
pub fn ensure_state_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
}
