//! `PathChange`: what a sync found for one path, comparing disk with the store.

/// The verdict of `classify_path` for one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum PathChange {
    /// Indexed, and its content hash matches the record: no work.
    Unchanged,
    /// Not indexed, and a file to index: extract it.
    Added,
    /// Indexed, and its content hash differs: extract it again.
    Modified,
    /// Indexed, and gone, out of scope, or no longer text to index: delete its rows.
    Removed,
    /// Not indexed and nothing to index: no work.
    Absent,
    /// Present but could not be read; its rows, if any, are kept, and the path is reported as failed.
    Unreadable(String),
}
