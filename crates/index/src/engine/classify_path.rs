//! `classify_path`: compare one path on disk with its record.

use std::path::Path;

use ::repo_state::engine::path_change::PathChange;
use ::source_files::hash_content;
use ::source_files::indexed_text;
use ::source_files::read_bounded_source;

/// The fork's per-path reconcile in `sync` for `root`/`path`: `tracked_hash` is the content hash the store records
/// for it (`None` when it is not indexed) and `in_scope` whether discovery would index it. A path out of scope or
/// missing on disk is `Removed` when tracked, else `Absent`. Otherwise the file is read as extraction reads it
/// (`read_bounded_source`, `indexed_text`: an oversize file hashes as its size stamp, unread) and its hash compared:
/// `Added`, `Modified` or `Unchanged`. A file that is not text to index (an MPEG transport stream named `.ts`) is
/// `Removed` when tracked, else `Absent`; one that cannot be read is `Unreadable`, and its rows are kept.
///
/// The fork first skips a tracked file whose size and modification time match its record without reading it; that
/// pre-filter needs the record's stat compared with a stat taken the way extraction takes it, which `::extract_base`
/// does not expose, so every candidate is read and hashed here.
pub(super) fn classify_path(root: &Path, path: &str, tracked_hash: Option<&str>, in_scope: bool) -> PathChange {
    let full = root.join(path);
    let gone = || if tracked_hash.is_some() { PathChange::Removed } else { PathChange::Absent };
    if !in_scope || !full.exists() {
        return gone();
    }
    let source = match read_bounded_source(&full) {
        Ok(source) => source,
        Err(err) => return PathChange::Unreadable(err.to_string()),
    };
    let Some(text) = indexed_text(path, &source) else {
        return gone();
    };
    match tracked_hash {
        None => PathChange::Added,
        Some(hash) if hash == hash_content(&text) => PathChange::Unchanged,
        Some(_) => PathChange::Modified,
    }
}
