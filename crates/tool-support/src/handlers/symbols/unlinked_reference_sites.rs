//! `unlinked_reference_sites`: where the index holds failed references with given names, for the callers'
//! unlinked-references note.

use std::collections::HashSet;

use ::shared::Node;
use ::shared::UnresolvedReference;
use ::store::ReferenceReads;
use ::store::StoreError;

use super::failed_reference_sites::failed_reference_sites;
use crate::project::IndexedProject;

/// The sites (`failed_reference_sites`) of every failed reference whose from-node is stored and whose name tail or
/// whose full name is one of `names`, each reference once, for `unlinked_callers_note`. The MCP callers answer
/// (`neighbour_answer`) reads it through `unlinked_names_note`; it is public so that a CLI printer of the same note can read it too rather than
/// copy the path rule. No names reads nothing. A store read error is returned for the caller to report.
pub fn unlinked_reference_sites(
    project: &IndexedProject,
    names: &[&str],
) -> Result<Vec<(String, u32)>, StoreError> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let store = project.graph().store();
    let by_tail = ReferenceReads::failed_references_named(store, names)?;
    let by_full_name = store.failed_references_with_full_name(names)?;
    Ok(failed_reference_sites(each_reference_once(by_tail.into_iter().chain(by_full_name))))
}

/// The rows in order, less each row whose `row_id` an earlier row already had. Both store reads set `row_id`; a row
/// without one is kept, since nothing says it repeats another.
fn each_reference_once(
    rows: impl Iterator<Item = (UnresolvedReference, Node)>,
) -> Vec<(UnresolvedReference, Node)> {
    let mut seen = HashSet::new();
    rows.filter(|(reference, _)| reference.row_id.is_none_or(|id| seen.insert(id))).collect()
}
