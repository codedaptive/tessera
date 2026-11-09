//! `InstallStamp::read`.

use super::InstallStamp;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

impl InstallStamp {
    /// Reads the executable's metadata, following symlinks and preserving metadata errors.
    pub fn read(path: &Path) -> std::io::Result<InstallStamp> {
        let metadata = std::fs::metadata(path)?;
        Ok(InstallStamp {
            dev: metadata.dev(),
            ino: metadata.ino(),
            size: metadata.len(),
            mtime: metadata.modified().ok(),
        })
    }
}
