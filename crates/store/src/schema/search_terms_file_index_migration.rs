//! `search_terms_file_index_migration`: the step from version 5 to 6, which drops `search_terms`' file index.

use persistence_kit::{Migration, SchemaOperation};

/// Version 5 to 6: drops `idx_search_terms_file`. `delete_rows_of_file` deletes a file's `search_terms` rows by its
/// node ids, which the primary key `(node_id, term)` serves, so nothing reads an index on `file_path` alone. The Kit
/// runs `DROP INDEX IF EXISTS`, and `store_indices` does not declare the index, so on a fresh file the step finds
/// nothing to drop.
pub(super) fn search_terms_file_index_migration() -> Migration {
    Migration {
        from_version: 5,
        to_version: 6,
        operations: vec![SchemaOperation::DropIndex {
            name: "idx_search_terms_file".into(),
        }],
    }
}
