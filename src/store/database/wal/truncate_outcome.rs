//! Whether Kit maintenance reached its checkpoint before stopping.

/// A checkpoint can still be busy; the next size measurement decides whether to retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::store::database) enum TruncateOutcome {
    Checkpointed,
    Refused,
}
