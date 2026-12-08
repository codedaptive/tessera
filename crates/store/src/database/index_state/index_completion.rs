//! `IndexCompletion`: whether an index's last job finished.
//! No sibling test: a plain enum. `zit_completion` (`completion_tests.rs`) proves which state shows each value.

/// What an index's own metadata shows about its last job (server spec rule 56), read per store by `Store::completion`
/// and `Store::own_completion`; a stack's folded answer by `LayeredStore::completion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexCompletion {
    /// No incomplete mark and a write count recorded: its last job finished.
    Complete,
    /// The incomplete mark is set: a job started and has not finished, because it is still running or was cut short.
    Incomplete,
    /// Neither a write count nor a mark: no finished job is recorded on this index and none is marked as started; either
    /// never indexed or made before rule 56. Nothing shows whether its last job finished, so it is not complete, and an
    /// answer from it gives `incomplete-index`.
    Unrecorded,
}
