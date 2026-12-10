//! `write_target_gitignore`: give the target's data directory a `.gitignore` when it has none.

use std::io::{ErrorKind, Write};
use std::path::Path;

use store::location::{code_graph_dir_in, create_directory_in};

use super::{nonce_hex, random_bytes::random_bytes, OwnFile, SeedError};

/// The file every data directory carries.
const GITIGNORE: &str = ".gitignore";

/// Write `<target_dir>/.gitignore` with the standard text, the one `init` writes (server spec rule 0: `*` alone, no
/// `!.gitignore` line). The fork's `writeTargetGitignore` (seed.ts:601-614) copies the source's file; Ting does not,
/// so a seed never carries the source's text into the target. Created exclusively, so one already there
/// (another initializer's, a user's) stays as it is and None is returned; otherwise the file as written.
pub(super) fn write_target_gitignore(target_dir: &Path) -> Result<Option<OwnFile>, SeedError> {
    let content = standard_gitignore()?;
    let path = target_dir.join(GITIGNORE);
    let mut file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    file.write_all(&content)?;
    Ok(OwnFile::read(&path))
}

/// The `.gitignore` `create_directory_in` writes into a new data directory, read from a scratch folder it
/// initializes, so the seed keeps no second copy of the text (the fork's `standardGitignore`, seed.ts:622-630). The
/// text is the same in every data folder, so the scratch uses the default name and reads no `CCTING_DIR`.
fn standard_gitignore() -> Result<Vec<u8>, SeedError> {
    let scratch = std::env::temp_dir().join(format!(
        "tessera-gitignore-{}-{}",
        std::process::id(),
        nonce_hex(&random_bytes::<4>()?)
    ));
    let content = create_directory_in(&scratch, None)
        .and_then(|()| std::fs::read(code_graph_dir_in(&scratch, None).join(GITIGNORE)));
    let _ = std::fs::remove_dir_all(&scratch);
    Ok(content?)
}
