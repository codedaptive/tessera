//! `is_file_stale_on_disk`: whether a file's content on disk differs from its index record (rule 33's hash test).

use ::server_core::projects::ProjectHandle;
use ::graph::disk::path_within_root;
use ::tool_support::project::IndexedProject;

/// The fork's `isFileStaleOnDisk` (fork #1474), by spec rule 33's hash test (`is_stale`): true when the indexed file
/// `rel_path` is on disk with content whose hash (`hash_content` of `indexed_hash_input`, as the index computes it) is
/// not the recorded one, whatever its size and mtime. A file with no record, outside the root, missing, or that
/// cannot be read is not stale: there is no slice of it to get wrong. The fork skips the hash when size and mtime
/// match and caches each answer for two seconds; this hashes on every call.
pub fn is_file_stale_on_disk(project: &IndexedProject, rel_path: &str) -> bool {
    let Ok(Some(record)) = project.graph().store().file_by_path(rel_path) else {
        return false;
    };
    let Some(path) = path_within_root(project.root(), rel_path) else {
        return false;
    };
    ::tool_support::handlers::xiu::is_stale(Some(&record), &path)
}
