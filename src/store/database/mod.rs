//! The index database on PersistenceKit: `Store`, opened by the one writer (the builder) or by readers (the
//! server); batched writes in one transaction; the lookups other lanes need, as Kit predicates on plain indexes
//! (design note `store-core-design.md`, section 5); deleting a file's rows for a sync; counts.

mod all_files;
mod ascending;
mod batch_report;
mod close;
mod cobol_files_by_stem;
mod connection;
mod counts;
mod delete_file_rows;
mod delete_references_by_row_id;
mod edge_kind_counts;
mod edges_in;
mod edges_into;
mod edges_out;
mod edges_out_of;
mod file_by_path;
mod file_hashes;
mod file_language_counts;
mod graph_counts;
mod in_transaction;
mod insert_edges;
mod insert_nodes;
mod is_wal_database;
mod kinds_in;
mod kit_error;
mod kit_storage;
mod lock_connection;
mod metadata;
mod node_by_id;
mod node_kind_counts;
mod node_values;
mod nodes_by_file;
mod nodes_by_ids;
mod nodes_by_kind;
mod nodes_by_lower_name;
mod nodes_by_name;
mod nodes_by_name_prefix;
mod nodes_by_qualified_name;
mod open_reader;
mod open_writer;
mod park_references;
mod path;
mod pending_references_after;
mod query_mapped;
mod reconnect;
mod reference_kinds_in;
mod reference_values;
mod references_from;
mod references_from_nodes;
mod require_writer;
mod rows;
mod schema_version;
mod set_metadata;
mod store;
mod store_batch;
mod store_error;
#[cfg(test)]
mod test_references;
#[cfg(test)]
mod test_store;
mod text_eq;
mod text_in_chunks;
mod value_counts;
mod write_batch;
mod write_transaction;

pub use batch_report::BatchReport;
pub use graph_counts::GraphCounts;
pub use store::Store;
pub use store_batch::StoreBatch;
pub use store_error::StoreError;

#[cfg(test)]
mod all_files_tests;
#[cfg(test)]
mod close_tests;
#[cfg(test)]
mod cobol_files_by_stem_tests;
#[cfg(test)]
mod counts_tests;
#[cfg(test)]
mod delete_file_rows_tests;
#[cfg(test)]
mod delete_references_by_row_id_tests;
#[cfg(test)]
mod edge_kind_counts_tests;
#[cfg(test)]
mod edges_in_tests;
#[cfg(test)]
mod edges_into_tests;
#[cfg(test)]
mod edges_out_of_tests;
#[cfg(test)]
mod edges_out_tests;
#[cfg(test)]
mod file_by_path_tests;
#[cfg(test)]
mod file_hashes_tests;
#[cfg(test)]
mod file_language_counts_tests;
#[cfg(test)]
mod in_transaction_tests;
#[cfg(test)]
mod insert_edges_tests;
#[cfg(test)]
mod insert_nodes_tests;
#[cfg(test)]
mod is_wal_database_tests;
#[cfg(test)]
mod kinds_in_tests;
#[cfg(test)]
mod kit_error_tests;
#[cfg(test)]
mod kit_storage_tests;
#[cfg(test)]
mod metadata_tests;
#[cfg(test)]
mod node_by_id_tests;
#[cfg(test)]
mod node_kind_counts_tests;
#[cfg(test)]
mod node_values_tests;
#[cfg(test)]
mod nodes_by_file_tests;
#[cfg(test)]
mod nodes_by_ids_tests;
#[cfg(test)]
mod nodes_by_kind_tests;
#[cfg(test)]
mod nodes_by_lower_name_tests;
#[cfg(test)]
mod nodes_by_name_prefix_tests;
#[cfg(test)]
mod nodes_by_name_tests;
#[cfg(test)]
mod nodes_by_qualified_name_tests;
#[cfg(test)]
mod open_reader_tests;
#[cfg(test)]
mod open_writer_tests;
#[cfg(test)]
mod park_references_tests;
#[cfg(test)]
mod pending_references_after_tests;
#[cfg(test)]
mod query_mapped_tests;
#[cfg(test)]
mod reference_kinds_in_tests;
#[cfg(test)]
mod reference_values_tests;
#[cfg(test)]
mod references_from_nodes_tests;
#[cfg(test)]
mod references_from_tests;
#[cfg(test)]
mod schema_version_tests;
#[cfg(test)]
mod set_metadata_tests;
#[cfg(test)]
mod store_error_tests;
#[cfg(test)]
mod text_in_chunks_tests;
#[cfg(test)]
mod value_counts_tests;
#[cfg(test)]
mod write_batch_tests;
#[cfg(test)]
mod write_transaction_tests;
