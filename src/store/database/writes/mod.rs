//! The writes: batches of rows, deleting a file's rows, parking and deleting references, metadata.

pub(super) mod batch_report;
pub(super) mod delete_file_rows;
pub(super) mod delete_references_by_row_id;
pub(super) mod insert_edges;
pub(super) mod insert_nodes;
pub(super) mod node_values;
pub(super) mod park_references;
pub(super) mod reference_values;
pub(super) mod set_metadata;
pub(super) mod store_batch;
pub(super) mod write_batch;

pub use batch_report::BatchReport;
pub use store_batch::StoreBatch;

#[cfg(test)]
mod delete_file_rows_tests;
#[cfg(test)]
mod delete_references_by_row_id_tests;
#[cfg(test)]
mod insert_edges_tests;
#[cfg(test)]
mod insert_nodes_tests;
#[cfg(test)]
mod node_values_tests;
#[cfg(test)]
mod park_references_tests;
#[cfg(test)]
mod reference_values_tests;
#[cfg(test)]
mod set_metadata_tests;
#[cfg(test)]
mod write_batch_tests;
