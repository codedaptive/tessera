//! `own_lock_verdict`: whether a writer lock a seed just took is the seed's to use and release.

/// True when the lock is the seed's own: `acquired` (the try answered `Acquired`) and the record read before the
/// try (`existing_pid`, None when there was none) did not name this process (`own_pid`). `try_acquire_writer_lock`
/// answers `Acquired` to a process that already holds the lock, and `release_writer_lock` removes any record with
/// this process's pid, so a seed taking a lock another part of this process holds (the builder's hold on the
/// source or the target) would strip that holder's fence when it released. The fork's `FileLock` never re-enters
/// (seed.ts:421-439), so such a try is a miss: `SourceBusy` for the source, `TargetLocked` for the target.
pub(super) fn own_lock_verdict(existing_pid: Option<u32>, own_pid: u32, acquired: bool) -> bool {
    existing_pid != Some(own_pid) && acquired
}
