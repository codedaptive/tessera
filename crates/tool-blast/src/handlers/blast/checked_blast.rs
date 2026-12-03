//! `CheckedBlast`: one blast call's inputs once every check before the index read has passed.
//! No sibling test: a plain type. `check_blast_tests.rs` proves how it is filled.

use ::tool_support::queries_shared::ChangedSet;

/// What `check_blast` read and checked outside the one-state read: the answer's format, the walk depth and the
/// diff, so the read itself only walks the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckedBlast {
    /// `text`, `markdown` or `json`.
    pub format: &'static str,
    /// The walk's depth limit; `None` for the full closure.
    pub depth: Option<u32>,
    /// The changed files and the comparison they were read from.
    pub diff: ChangedSet,
}
