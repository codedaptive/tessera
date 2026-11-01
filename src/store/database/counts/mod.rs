//! Counts of rows, of node and edge kinds, and of file languages.

pub(super) mod counts;
pub(super) mod edge_kind_counts;
pub(super) mod file_language_counts;
pub(super) mod graph_counts;
pub(super) mod node_kind_counts;
pub(super) mod value_counts;

pub use graph_counts::GraphCounts;

#[cfg(test)]
mod counts_tests;
#[cfg(test)]
mod edge_kind_counts_tests;
#[cfg(test)]
mod file_language_counts_tests;
#[cfg(test)]
mod node_kind_counts_tests;
#[cfg(test)]
mod value_counts_tests;
