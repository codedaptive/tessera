//! `install_seed`: put the staged copy at the target's database path, under the target's writer lock.

use std::io::ErrorKind;

use host_lock::writer::{release_writer_lock, WRITER_LOCK_FILE};

use super::clean_up_seed_files::clean_up_seed_files;
use super::seed_files::SeedFiles;
use super::side_file::side_file;
use super::take_writer_lock::take_writer_lock;
use super::write_target_gitignore::write_target_gitignore;
use super::{stamp_seed_nonce, OwnFile, SeedError};

/// Take the target's `writer.pid` (`TargetLocked` when another holder keeps it), install, and return the nonce
/// (the fork's seedFromSibling, seed.ts:714-746). A failed install cleans up while still holding the lock.
pub(super) fn install_seed(files: &mut SeedFiles) -> Result<String, SeedError> {
    if !take_writer_lock(&files.target)? {
        return Err(SeedError::TargetLocked(files.target.clone()));
    }
    let installed = link_into_place(files);
    if installed.is_err() {
        clean_up_seed_files(files, true);
    }
    release_writer_lock(&files.target, WRITER_LOCK_FILE);
    installed
}

/// Under the lock: never over a database, so two seeders of one worktree cannot both install and a reader never
/// sees a half-written file.
fn link_into_place(files: &mut SeedFiles) -> Result<String, SeedError> {
    if files.db.exists() {
        return Err(SeedError::TargetTaken(files.target.clone()));
    }
    // Another seed's cleanup may have removed the `.gitignore` this one relied on.
    if let Some(own) = write_target_gitignore(&files.source_dir, &files.dir)? {
        files.gitignore = Some(own);
    }
    let nonce = stamp_seed_nonce(&files.staged)?;
    // No database yet, so any WAL, shm or journal here is left from an earlier one; SQLite would replay a stale WAL
    // into the new file.
    for suffix in ["-wal", "-shm", "-journal"] {
        match std::fs::remove_file(side_file(&files.db, suffix)) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
    }
    let wal = side_file(&files.db, "-wal");
    std::fs::OpenOptions::new().write(true).create_new(true).open(&wal)?;
    files.wal = OwnFile::read(&wal);
    match std::fs::hard_link(&files.staged, &files.db) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(SeedError::TargetTaken(files.target.clone()));
        }
        // No hard links on this filesystem: the lock and the check above stand in for link's no-replace.
        Err(_) => std::fs::rename(&files.staged, &files.db)?,
    }
    // One name only: a database with a second link reads as shared to the copied-lock checks (`IndexIdentity`).
    let _ = std::fs::remove_file(&files.staged);
    Ok(nonce)
}
