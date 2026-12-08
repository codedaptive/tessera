//! `take_writer_lock`: take a worktree's `writer.pid` for a seed, with a short retry.

use std::path::Path;
use std::time::Duration;

use host_lock::writer::{WriterAcquire, WRITER_LOCK_FILE};

use super::own_lock_verdict::own_lock_verdict;
use super::{retry_lock, SeedError};
use crate::folder::{read_writer_lock_in, try_acquire_writer_lock_in};

/// Tries, and the pause between them: the fork's `LOCK_ATTEMPTS` and `LOCK_RETRY_MS` (seed.ts:426-427). A
/// writer holds the lock across one job; past four pauses the holder is busy and the seed gives up.
const LOCK_ATTEMPTS: u32 = 5;
const LOCK_RETRY: Duration = Duration::from_millis(100);

/// The writer-lock mode a seed's record carries.
const SEED_LOCK_MODE: &str = "seed";

/// Take `root`'s writer lock in `folder`: Ok(true) when this seed now holds it (the caller releases it with
/// `release_writer_lock_in`), Ok(false) when another holder, this process included (`own_lock_verdict`), kept it
/// through every try, and an error when the lock could not be written.
pub(super) fn take_writer_lock(root: &Path, folder: Option<&str>) -> Result<bool, SeedError> {
    let taken =
        retry_lock(LOCK_ATTEMPTS, LOCK_RETRY, &mut || try_writer_lock_once(root, folder), &mut std::thread::sleep);
    taken.transpose().map(|held| held.is_some())
}

/// One try: Some(Ok) when the lock is this seed's own, None for a miss, Some(Err) when it could not be written.
/// The record is read before the try, since an `Acquired` answer alone does not say whether this process held the
/// lock already. The read and the try cannot race another take in this process: a seed runs on the builder's job
/// runner, the only thread that takes `writer.pid` (`seed_from_sibling`).
pub(super) fn try_writer_lock_once(root: &Path, folder: Option<&str>) -> Option<Result<(), SeedError>> {
    let existing_pid = read_writer_lock_in(root, folder, WRITER_LOCK_FILE).map(|holder| holder.pid);
    match try_acquire_writer_lock_in(root, folder, SEED_LOCK_MODE, WRITER_LOCK_FILE) {
        Ok(acquire) => {
            let acquired = matches!(acquire, WriterAcquire::Acquired { .. });
            own_lock_verdict(existing_pid, std::process::id(), acquired).then_some(Ok(()))
        }
        Err(error) => Some(Err(SeedError::from(error))),
    }
}
