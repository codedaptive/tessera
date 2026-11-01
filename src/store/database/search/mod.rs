//! What a search sidecar reads: the node catalog in row order and the revision counter.

pub(super) mod bump_revision;
pub(super) mod catalog_node;
pub(super) mod catalog_rows;
pub(super) mod node_catalog_after;
pub(super) mod node_catalog_of_file;
pub(super) mod read_revision;
pub(super) mod revision;
pub(super) mod revision_key;

pub use catalog_node::CatalogNode;

#[cfg(test)]
mod bump_revision_tests;
#[cfg(test)]
mod node_catalog_after_tests;
#[cfg(test)]
mod node_catalog_of_file_tests;
#[cfg(test)]
mod read_revision_tests;
#[cfg(test)]
mod revision_tests;
