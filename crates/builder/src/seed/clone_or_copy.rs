//! `clone_or_copy`: copy the source database file to the staging name.

use std::path::Path;

use super::{SeedError, SeedMethod};

/// Clone `source` to `staged` on macOS (APFS `clonefile(2)` through `/bin/cp -c`, which shares the blocks), and
/// copy it anywhere else or when the clone fails, removing what `cp` left first (the fork's `cloneOrCopy`,
/// seed.ts:478-490). `cp`'s output is discarded: its failure only selects the copy. The fork bounds `cp` with a
/// 60 s timeout; std's `Command` has none, and a clone is a metadata-only call.
pub(super) fn clone_or_copy(source: &Path, staged: &Path) -> Result<SeedMethod, SeedError> {
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        let cloned = Command::new("/bin/cp")
            .arg("-c")
            .arg(source)
            .arg(staged)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if cloned {
            return Ok(SeedMethod::Clone);
        }
        let _ = std::fs::remove_file(staged);
    }
    std::fs::copy(source, staged)?;
    Ok(SeedMethod::Copy)
}
