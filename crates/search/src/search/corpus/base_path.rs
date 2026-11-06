//! `base_path`: one base tier file of the sidecar.

use std::path::{Path, PathBuf};

use super::base_prefix::BASE_PREFIX;

/// The base tier beside `sidecar` that the rebuild of `generation` wrote. Each rebuild writes a new file and never
/// edits it, so a reader still holding an older base reads a whole, unchanging file while the writer moves on; a file
/// is never renamed over one a reader may have open (SQLite's WAL index would then be shared by two files).
pub(super) fn base_path(sidecar: &Path, generation: i64) -> PathBuf {
    sidecar.with_file_name(format!("{BASE_PREFIX}{generation}.db"))
}
