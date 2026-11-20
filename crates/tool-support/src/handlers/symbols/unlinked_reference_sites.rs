//! `unlinked_reference_sites`: where the index holds failed references with given names, for the unlinked-callers
//! note.

use ::store::ReferenceReads;
use ::store::StoreError;

use super::failed_reference_sites::failed_reference_sites;
use crate::project::IndexedProject;

/// The sites (`failed_reference_sites`) of every failed reference whose name tail is one of `names`. No names reads
/// nothing. A store read error is returned for the answer to report.
pub(crate) fn unlinked_reference_sites(
    project: &IndexedProject,
    names: &[&str],
) -> Result<Vec<(String, u32)>, StoreError> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let rows = ReferenceReads::failed_references_named(project.graph().store(), names)?;
    Ok(failed_reference_sites(rows))
}
