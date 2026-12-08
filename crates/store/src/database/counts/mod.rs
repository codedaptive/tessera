//! Counts of rows, of node and edge kinds, of file languages, of parsed files per language, and of files whose
//! symbols are missing (failed to parse).

pub(super) mod counts;
pub(super) mod edge_kind_counts;
pub(super) mod failed_parse_count;
pub(super) mod file_language_counts;
pub(super) mod graph_counts;
pub(super) mod missing_symbols_count;
pub(super) mod node_kind_counts;
pub(super) mod parsed_file_counts;
pub(super) mod value_counts;
pub use graph_counts::GraphCounts;
#[cfg(test)]
mod counts_tests;
#[cfg(test)]
mod edge_kind_counts_tests;
#[cfg(test)]
mod file_language_counts_tests;
#[cfg(test)]
mod missing_symbols_count_tests;
#[cfg(test)]
mod node_kind_counts_tests;
#[cfg(test)]
mod parsed_file_counts_tests;
#[cfg(test)]
mod value_counts_tests;
