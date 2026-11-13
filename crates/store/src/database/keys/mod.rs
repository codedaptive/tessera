//! The keys rows are named by instead of their row ids: an edge by the edges table's unique key, a reference by its
//! identifying columns.

mod edge_key;
mod edge_key_from_edge;
mod reference_key;
mod reference_key_from_reference;
pub use edge_key::EdgeKey;
pub use reference_key::ReferenceKey;
#[cfg(test)]
mod edge_key_from_edge_tests;
#[cfg(test)]
mod reference_key_from_reference_tests;
