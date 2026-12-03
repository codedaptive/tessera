//! Read failures are tool failures; no graph or filesystem error is disguised as a successful miss.
use super::FileSnapshot;
use ::server_core::projects::ProjectHandle;
use ::graph::disk::path_within_root;
use crate::explore::dedup::file_fingerprint;
use ::tool_support::handlers::xiu::is_stale;
use ::tool_support::project::IndexedProject;

/// The disk text of `path` under the project root, its fingerprint, and whether it is stale: an indexed file whose
/// disk text fails rule 33's hash test against its record (`is_stale`), whatever its size and mtime. A file with no
/// record is not stale here.
pub(crate) fn read_explore_file(
    project: &IndexedProject,
    path: &str,
) -> Result<FileSnapshot, String> {
    let full = path_within_root(project.root(), path).ok_or_else(|| {
        format!("source file `{path}` is missing, unreadable or outside the project root")
    })?;
    let bytes = std::fs::read(&full).map_err(|e| format!("reading source `{path}`: {e}"))?;
    let text =
        String::from_utf8(bytes).map_err(|e| format!("reading source `{path}` as UTF-8: {e}"))?;
    let record = project
        .graph()
        .store()
        .file_by_path(path)
        .map_err(|e| e.to_string())?;
    let stale = record.is_some_and(|r| is_stale(Some(&r), &full));
    let fingerprint = file_fingerprint(&text);
    Ok(FileSnapshot {
        text,
        fingerprint,
        stale,
    })
}
