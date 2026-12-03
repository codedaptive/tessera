//! `stale_files`: which of an answer's used files differ on disk from the index.
//! No sibling test: it reads files on disk. `zit_index_state_stale_callers` and `zit_index_state_stale_impact`
//! (crates/tessera/tests/tools/tool_index_state.rs) prove it.

use std::path::Path;

use ::shared::FileRecord;

use crate::handlers::xiu::is_stale;

/// The paths of `records` whose file under `root` fails rule 33's hash test against its record (`is_stale`), in the
/// order given: the files rule 53 has the answer list as stale.
pub fn stale_files(root: &Path, records: &[FileRecord]) -> Vec<String> {
    records
        .iter()
        .filter(|record| is_stale(Some(record), &root.join(&record.path)))
        .map(|record| record.path.clone())
        .collect()
}
