//! `search_counts_migration`: the step from version 2 to 3, which flags an index whose BM25 counts are not built.

use persistence_kit::{Migration, SchemaOperation};

/// Set `search_counts_pending` only where `nodes` has rows, as `synthesis_inputs_migration` sets its flag.
const SQL: &str = "INSERT OR REPLACE INTO project_metadata (key, value, updated_at) SELECT 'search_counts_pending', '1', 0 WHERE EXISTS (SELECT 1 FROM nodes);";

/// Version 2 to 3. The count tables `search_lengths` and `search_terms` are declared, so the Kit creates them before
/// it runs migrations; this step only marks an index that already holds nodes, whose counts the writer open then
/// builds (`backfill_search_counts`) and whose flag it clears. A fresh file replays this step with no nodes and gets
/// no flag.
pub(super) fn search_counts_migration() -> Migration {
    Migration {
        from_version: 2,
        to_version: 3,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some(SQL.to_string()),
            postgresql: None,
        }],
    }
}
