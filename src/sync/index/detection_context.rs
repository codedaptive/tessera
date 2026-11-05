//! Filesystem inputs for project framework detection.

use std::path::Path;

/// The fork's detection context (`4fdda779`, `src/extraction/index.ts`:2214-2293).
/// Graph queries are empty because detection uses filesystem inputs, including during sync when the store is populated.
pub(in crate::sync) struct DetectionContext<'a> {
    pub(super) root: &'a Path,
    pub(super) files: &'a [String],
}
