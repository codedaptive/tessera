//! Whether Kit maintenance reached its checkpoint before stopping.

/// The outcome of a writer-only [`Store::truncate_wal`](crate::Store::truncate_wal) call.
/// A checkpoint can still be busy; the next size measurement decides whether to retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TruncateOutcome {
    /// The Kit's TRUNCATE checkpoint ran, stopping before VACUUM. It may have been busy, so this does not
    /// mean the WAL is empty.
    Checkpointed,
    /// Nothing ran: a reader (no Kit maintenance), a write transaction open on this Store (Kit NotQuiescent;
    /// never a checkpoint mid-transaction), disk capacity or another Kit refusal.
    Refused,
}
