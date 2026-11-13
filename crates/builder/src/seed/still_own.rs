//! `still_own`: whether a file is still the one a seed wrote.

use super::OwnFile;

/// True when `now` (the file at the name today, None if it is gone) has the device, inode and bytes the seed wrote
/// (`written`): the fork's `removeIfStillOwn` check (seed.ts:587-593).
pub fn still_own(written: &OwnFile, now: Option<&OwnFile>) -> bool {
    now == Some(written)
}
