//! `bracket_error`: the Kit error a Store bracket's block returns to fail the Kit's bracket.

use persistence_kit::StorageError;

/// A Kit error reading `"{op}: {reason}"`. A bracket's block (`Store::with_cold_build`,
/// `Store::with_bulk_index_window`) returns one to fail the Kit's bracket, which closes it either way; when the
/// caller's own function failed, the bracket returns that function's error in its place.
pub(super) fn bracket_error(op: &str, reason: &str) -> StorageError {
    StorageError::BackendError {
        underlying: format!("{op}: {reason}"),
    }
}
