//! `heal_zero_node_rows`: drop wiped records so full reconciliation can extract them again.

use crate::extract::FILE_LEVEL_LANGUAGES;
use crate::store::{Store, StoreError};

/// The fork's `healZeroNodeRows` (`4fdda779`, `src/extraction/index.ts`:3293-3316): even an empty file in a
/// symbol-bearing language keeps a file node, so an error-free zero-node record is a wiped parse. Its matching
/// hash would otherwise keep reconciliation from repairing it. File-level languages legitimately have no nodes;
/// rows with recorded errors are deliberate skip markers, so both are kept. Like the fork, healing has no
/// cancellation checkpoint. Returns the number of records deleted, not the number of nodes.
pub(super) fn heal_zero_node_rows(store: &Store) -> Result<usize, StoreError> {
    let mut healed = 0;
    for record in store.all_files()? {
        if record.node_count == 0
            && !FILE_LEVEL_LANGUAGES.contains(&record.language)
            && record.errors.as_ref().is_none_or(Vec::is_empty)
        {
            store.delete_file_rows(&record.path)?;
            healed += 1;
        }
    }
    Ok(healed)
}
