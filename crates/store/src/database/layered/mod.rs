//! The layered read API: the traits a reader can read the index through, and `Store`'s single-layer impls.

mod catalog_reads;
mod count_reads;
mod edge_reads;
mod file_reads;
mod index_layer;
mod index_read;
mod layer_id;
mod node_reads;
mod reference_reads;
mod stats_reads;
mod store_catalog_reads;
mod store_count_reads;
mod store_edge_reads;
mod store_file_reads;
mod store_index_layer;
mod store_node_reads;
mod store_reference_reads;
mod store_stats_reads;
pub use catalog_reads::CatalogReads;
pub use count_reads::CountReads;
pub use edge_reads::EdgeReads;
pub use file_reads::FileReads;
pub use index_layer::IndexLayer;
pub use index_read::IndexRead;
pub use layer_id::LayerId;
pub use node_reads::NodeReads;
pub use reference_reads::ReferenceReads;
pub use stats_reads::StatsReads;

#[cfg(test)]
mod index_read_tests;
#[cfg(test)]
mod layer_id_tests;
#[cfg(test)]
mod store_catalog_reads_tests;
#[cfg(test)]
mod store_count_reads_tests;
#[cfg(test)]
mod store_edge_reads_tests;
#[cfg(test)]
mod store_file_reads_tests;
#[cfg(test)]
mod store_index_layer_tests;
#[cfg(test)]
mod store_node_reads_tests;
#[cfg(test)]
mod store_reference_reads_tests;
#[cfg(test)]
mod store_stats_reads_tests;
