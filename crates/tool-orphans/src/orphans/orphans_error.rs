//! `OrphansError`: why `find_orphans` could not produce a report (fork orphans.ts `MentionSearchIncompleteError`,
//! and the search failure `runOrphans` reports).

use store::StoreError;

/// Why `find_orphans` stopped. Each displays as its message alone.
#[derive(Debug)]
pub enum OrphansError {
    /// An index read failed.
    Store(StoreError),
    /// The text-mention check could not settle a name, so its suspects cannot be called orphaned.
    MentionSearchIncomplete(String),
    /// The text-mention search could not run.
    Search(String),
}
