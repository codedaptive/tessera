//! `metadata_guard`: the watcher's `is_unchanged` hook over the disk and the index's records.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use super::is_file_state_current::is_file_state_current;
use crate::extract::SourceStat;
use crate::shared::FileRecord;

type RecordLookup = Arc<dyn Fn(&str) -> Option<FileRecord> + Send + Sync>;

/// The fork's guard closure: one `stat` and one record lookup per source event, true when the file under `root`
/// still matches its record (`is_file_state_current`). A file that cannot be stat'ed, or is not a regular file,
/// counts as changed, so the sync reconciles it.
pub(super) fn metadata_guard(root: PathBuf, lookup: RecordLookup) -> Arc<dyn Fn(&str) -> bool + Send + Sync> {
    Arc::new(move |rel: &str| is_file_state_current(stat(&root, rel), lookup(rel).as_ref()))
}

/// The file's size and whole-millisecond modification time, as discovery records them (`read_bounded_source`,
/// 0 when the platform gives no time).
fn stat(root: &std::path::Path, rel: &str) -> Option<SourceStat> {
    let metadata = std::fs::metadata(root.join(rel)).ok().filter(|m| m.is_file())?;
    let modified_at = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_millis() as i64);
    Some(SourceStat { size: metadata.len(), modified_at })
}
