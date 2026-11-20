//! `unlinked_reference_sites`: where the index holds failed references with given names: the shared read behind
//! the callers' unlinked-references note, for the MCP answer and the CLI alike.

use ::store::ReferenceReads;
use ::store::StoreError;

use super::failed_reference_sites::failed_reference_sites;
use crate::project::IndexedProject;

/// The sites (`failed_reference_sites`) of every failed reference whose name tail is one of `names`, for
/// `unlinked_callers_note`: the one read the callers' note uses, in the MCP answer (`neighbour_answer`) and the CLI,
/// so the path rule and order live here only. No names reads nothing. A store read error is returned for the caller
/// to report.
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
