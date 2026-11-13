//! `take_writer_lock`: take a worktree's `writer.pid` for a seed, with a short retry.

use std::path::Path;
use std::time::Duration;

use host_lock::writer::{try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};

use super::{retry_lock, SeedError};

/// Tries, and the pause between them: the fork's `LOCK_ATTEMPTS` and `LOCK_RETRY_MS` (seed.ts:418-419). A
/// writer holds the lock across one job; past half a second the holder is busy and the seed gives up.
const LOCK_ATTEMPTS: u32 = 5;
const LOCK_RETRY: Duration = Duration::from_millis(100);

/// The writer-lock mode a seed's record carries.
pub(super) const SEED_LOCK_MODE: &str = "seed";

/// Take `root`'s writer lock: Ok(true) when this process now holds it (the caller releases it with
/// `release_writer_lock`), Ok(false) when another holder kept it through every try, and an error when the lock
/// could not be written.
pub(super) fn take_writer_lock(root: &Path) -> Result<bool, SeedError> {
    let taken = retry_lock(
        LOCK_ATTEMPTS,
        LOCK_RETRY,
        &mut || match try_acquire_writer_lock(root, SEED_LOCK_MODE, WRITER_LOCK_FILE) {
            Ok(WriterAcquire::Acquired { .. }) => Some(Ok(())),
            Ok(WriterAcquire::Taken { .. }) => None,
            Err(error) => Some(Err(SeedError::from(error))),
        },
        &mut std::thread::sleep,
    );
    taken.transpose().map(|held| held.is_some())
}
