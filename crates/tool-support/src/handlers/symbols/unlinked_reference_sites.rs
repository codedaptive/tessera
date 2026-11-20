//! `unlinked_reference_sites`: where the index holds failed references with given names, for the callers'
//! unlinked-references note.

use ::store::ReferenceReads;
use ::store::StoreError;

use super::failed_reference_sites::failed_reference_sites;
use crate::project::IndexedProject;

/// The sites (`failed_reference_sites`) of every failed reference whose from-node is stored and whose name tail is one of `names`, for
/// `unlinked_callers_note`. The MCP callers answer (`neighbour_answer`) reads it; it is public so that a CLI printer
/// of the same note can read it too rather than copy the path rule. No names reads nothing. A store read error is
/// returned for the caller to report.
pub fn unlinked_reference_sites(
    project: &IndexedProject,
    names: &[&str],
) -> Result<Vec<(String, u32)>, StoreError> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let rows = ReferenceReads::failed_references_named(project.graph().store(), names)?;
    Ok(failed_reference_sites(rows))
}
