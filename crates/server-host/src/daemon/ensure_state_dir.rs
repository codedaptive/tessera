//! Creating the state dir.

use std::path::Path;

/// Creates `dir` and any missing parents with mode 0700: the lock names the server's pid and the socket accepts
/// every request a client sends, so the directory is private to the user. An existing directory keeps the mode
/// its owner gave it (the mode applies only to directories created here, and the umask can only narrow it).
/// Off unix there is no mode to set: the directory gets the default permissions, as the fork's `mkdirSync` mode
/// is ignored on Windows.
pub fn ensure_state_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    // Off unix there is no mode to set (the doc above says why).
    #[cfg(not(unix))]
    {}
    builder.create(dir)
}
