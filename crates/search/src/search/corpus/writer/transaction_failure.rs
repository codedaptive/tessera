//! `TransactionFailure`: which step of a sidecar transaction failed.

/// Why `run_in_transaction` did not commit, each with its error text: the transaction could not start (the block
/// never ran), the block returned an error (the Kit rolled the transaction back), or the block succeeded and the
/// commit failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TransactionFailure {
    /// The Kit's error from starting the transaction.
    Begin(String),
    /// The block's own error, exactly as it returned it.
    Block(String),
    /// The Kit's error from committing after the block succeeded.
    Commit(String),
}
