//! Read failures are tool failures; no graph or filesystem error is disguised as a successful miss.
use super::FileSnapshot;
use ::source_files::hash_content;
use ::source_files::indexed_hash_input;
use ::source_files::stat_of;
use ::server_core::projects::ProjectHandle;
use ::graph::disk::path_within_root;
use crate::explore::dedup::file_fingerprint;
use ::tool_support::project::IndexedProject;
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
    let meta =
        std::fs::metadata(&full).map_err(|e| format!("reading source metadata `{path}`: {e}"))?;
    let stat = stat_of(&meta, meta.len());
    let record = project
        .graph()
        .store()
        .file_by_path(path)
        .map_err(|e| e.to_string())?;
    let stale = record.is_some_and(|r| {
        (r.size != stat.size || r.modified_at != stat.modified_at)
            && hash_content(&indexed_hash_input(stat.size, || text.clone())) != r.content_hash
    });
    let fingerprint = file_fingerprint(&text);
    Ok(FileSnapshot {
        text,
        fingerprint,
        stale,
    })
}
