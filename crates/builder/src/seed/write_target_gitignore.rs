//! `write_target_gitignore`: give the target's data directory a `.gitignore` when it has none.

use std::io::{ErrorKind, Write};
use std::path::Path;

use store::location::GITIGNORE_CONTENT;

use super::{OwnFile, SeedError};

/// The file every data directory carries.
const GITIGNORE: &str = ".gitignore";

/// Write `<target_dir>/.gitignore` with store's `GITIGNORE_CONTENT`, the standard text `init` writes (server spec
/// rule 0: a header line and a bare `*`, no `!.gitignore` line). The fork's `writeTargetGitignore` (seed.ts:601-614)
/// copies the source's file; Ting does not, so a seed never carries the source's text into the target. Created
/// exclusively, so one already there (another initializer's, a user's) stays as it is and None is returned; otherwise
/// the file as written.
pub(super) fn write_target_gitignore(target_dir: &Path) -> Result<Option<OwnFile>, SeedError> {
    let path = target_dir.join(GITIGNORE);
    let mut file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    file.write_all(GITIGNORE_CONTENT.as_bytes())?;
    Ok(OwnFile::read(&path))
}
