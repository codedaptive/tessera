//! `is_file_stale_on_disk`: whether a file changed after it was indexed.

use ::source_files::hash_content;
use ::source_files::indexed_hash_input;
use ::source_files::stat_of;
use ::server_core::projects::ProjectHandle;
use ::graph::disk::path_within_root;
use ::tool_support::project::IndexedProject;

/// The fork's `isFileStaleOnDisk` (fork #1474): true when the indexed file `rel_path` is on disk with a size or
/// whole-millisecond mtime other than its record's and content whose hash (`hash_content` of `indexed_hash_input`,
/// as the index computes it) is not the recorded one. A file with no record, outside the root, missing, or that
/// cannot be read is not stale: there is no slice of it to get wrong. The fork caches each answer for two seconds;
/// this checks on every call.
pub fn is_file_stale_on_disk(project: &IndexedProject, rel_path: &str) -> bool {
    let Ok(Some(record)) = project.graph().store().file_by_path(rel_path) else {
        return false;
    };
    let Some(path) = path_within_root(project.root(), rel_path) else {
        return false;
    };
    let Ok(metadata) = std::fs::metadata(&path) else {
        return false;
    };
    let stat = stat_of(&metadata, metadata.len());
    if stat.size == record.size && stat.modified_at == record.modified_at {
        return false;
    }
    let mut unreadable = false;
    let text = indexed_hash_input(stat.size, || match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => {
            unreadable = true;
            String::new()
        }
    });
    !unreadable && hash_content(&text) != record.content_hash
}
