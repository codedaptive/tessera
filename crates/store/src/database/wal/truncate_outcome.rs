//! Outcomes of a WAL checkpoint attempt.

/// The outcome of a writer-only [`Store::truncate_wal`](crate::Store::truncate_wal) call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TruncateOutcome {
    /// The Kit's TRUNCATE checkpoint ran, stopping before VACUUM. It may have been busy, so this does not
    /// mean the WAL is empty.
    Checkpointed,
    /// The result did not establish that the checkpoint ran. A reader runs no Kit maintenance; an open write
    /// transaction, insufficient disk capacity or another Kit refusal prevents the checkpoint. An unexpected
    /// successful maintenance result is also classified as `Refused`.
    Refused,
}
