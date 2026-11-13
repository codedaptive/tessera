//! `OwnFile::read`: a file's identity and bytes as they are now.

use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::OwnFile;

impl OwnFile {
    /// The file at `path` now, or None when it cannot be read (gone, or never written). Follows symlinks, as the
    /// fork's `snapshotOwnFile` does (seed.ts:578-585).
    pub(super) fn read(path: &Path) -> Option<OwnFile> {
        let metadata = std::fs::metadata(path).ok()?;
        let content = std::fs::read(path).ok()?;
        Some(OwnFile { dev: metadata.dev(), ino: metadata.ino(), content })
    }
}
