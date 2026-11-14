//! `FreshSyncFailure`: why one `--fresh` sync did not run to the end (fork 4fdda779 checkpoint.ts:274, :367).

/// `LockContended`: another writer holds the index, so the wait retries after a poll. `Failed`: the sync failed,
/// with its error text, which ends the wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FreshSyncFailure {
    LockContended,
    Failed(String),
}
