//! `file_stale`: whether a file on disk is behind the index, read from its record now.

use ::tool_support::handlers::xiu::is_stale;
use ::tool_support::project::IndexedProject;
use std::path::Path;

/// `is_stale` of the file at `path` against the record the index holds for `rel` at this moment, so a check after a
/// catch-up sees what the sync wrote. A record the store cannot read counts as none: the file is stale.
pub fn file_stale(project: &IndexedProject, rel: &str, path: &Path) -> bool {
    let record = project.graph().store().file_by_path(rel).ok().flatten();
    is_stale(record.as_ref(), path)
}
