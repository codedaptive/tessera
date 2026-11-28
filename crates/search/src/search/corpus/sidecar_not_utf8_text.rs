//! `sidecar_not_utf8_text`: the error text for a sidecar file path that is not UTF-8.

use std::path::Path;

/// The error text when the sidecar file at `path` cannot be opened because its path is not UTF-8 (the Kit takes a
/// path as a string).
pub(super) fn sidecar_not_utf8_text(path: &Path) -> String {
    format!("search sidecar: {} is not UTF-8", path.display())
}
