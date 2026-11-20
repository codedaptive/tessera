//! `unlinked_reference_sites`: where the index holds failed references with given names, for the unlinked-callers
//! note.

use ::store::ReferenceReads;

use crate::project::IndexedProject;

/// The file path and line of every failed reference whose name tail is one of `names`, sorted by path then line.
/// The path is the reference's own file, or its from-node's when that is absent or empty. No names reads nothing.
/// A store read error gives an empty list: the note is advisory, so the answer it would join stays as it is.
pub(crate) fn unlinked_reference_sites(project: &IndexedProject, names: &[&str]) -> Vec<(String, u32)> {
    if names.is_empty() {
        return Vec::new();
    }
    let Ok(rows) = ReferenceReads::failed_references_named(project.graph().store(), names) else {
        return Vec::new();
    };
    let mut sites: Vec<(String, u32)> = rows
        .into_iter()
        .map(|(r, from)| (r.file_path.filter(|p| !p.is_empty()).unwrap_or(from.file_path), r.line))
        .collect();
    sites.sort();
    sites
}
