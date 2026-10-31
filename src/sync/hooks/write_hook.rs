//! `write_hook`: write a hook file and make it executable.

use std::path::Path;

/// Writes `content` to `file` and sets it `0755`; the mode is skipped where it does not apply (Windows).
pub(super) fn write_hook(file: &Path, content: &str) -> std::io::Result<()> {
    std::fs::write(file, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755));
    }
    Ok(())
}
