//! `list_subdirectories`: the names of a directory's immediate subdirectories.

use super::sorted_utf8_names::sorted_utf8_names;
use std::path::Path;

/// The names of the immediate subdirectories of `dir` (a link to a directory counts), sorted by
/// `sorted_utf8_names`; empty when `dir` is missing or not a directory. A name that is not UTF-8 is left out.
pub(super) fn list_subdirectories(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    sorted_utf8_names(
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name()),
    )
}
