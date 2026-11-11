//! `is_file_stat_column`: whether a `files` column only mirrors the file system's stat.

/// True for `size` and `modified_at`: a sync refreshes them when a file is touched but its content is unchanged,
/// so a write of only these is not a content change. Every other `files` column says what was indexed.
pub(in crate::database) fn is_file_stat_column(column: &str) -> bool {
    matches!(column, "size" | "modified_at")
}
