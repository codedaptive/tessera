//! `index_layout_migration`: the step from version 7 to 8, which drops the indexes `store_indices` no longer
//! declares: the composite `unresolved_refs` indexes the partial indexes replace, and two `edges` indexes no read's
//! plan uses.

use persistence_kit::{Migration, SchemaOperation};

/// The indexes `store_indices` no longer declares. Of the seven `unresolved_refs` composites, six are led by
/// `status` and `idx_unresolved_file_status_id` by `file_path`; all seven held every row, pending and failed alike;
/// the partial indexes replace them. On `edges`, no read's plan uses
/// `idx_edges_source_kind`, since every lookup by `source` seeks the unique constraint's index, which leads with the
/// same column; nor `idx_edges_provenance`, since the reads' provenance terms (`IS NULL OR != 'heuristic'`) cannot
/// seek, and `idx_edges_kind` already serves the bare edge count's covering scan.
const DROPPED: [&str; 9] = [
    "idx_unresolved_status_id",
    "idx_unresolved_file_status_id",
    "idx_unresolved_status_tail",
    "idx_unresolved_status_kind_tail",
    "idx_unresolved_status_kind_name",
    "idx_unresolved_module_name",
    "idx_unresolved_module_member",
    "idx_edges_source_kind",
    "idx_edges_provenance",
];

/// Version 7 to 8, after `node_row_id_migration` (6 to 7): drops the nine indexes in `DROPPED`. The Kit runs
/// `DROP INDEX IF EXISTS`, and creates the declared indexes after the migration ladder, so on a version 7 file the
/// partial indexes `store_indices` declares appear after the drops, and on a fresh file the drops find nothing.
pub(super) fn index_layout_migration() -> Migration {
    Migration {
        from_version: 7,
        to_version: 8,
        operations: DROPPED
            .iter()
            .map(|name| SchemaOperation::DropIndex {
                name: name.to_string(),
            })
            .collect(),
    }
}
