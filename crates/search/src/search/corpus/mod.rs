//! search's modules from the tools lane.

mod base_path;
mod base_prefix;
mod build_base;
mod delta_path;
mod doc_row;
mod doc_tier;
mod match_parameters;
mod node_search_tokens;
mod oldest_readable_search_schema_version;
mod read_search_meta;
mod reader;
mod remove_base_files;
mod row_int;
mod row_text;
mod search_kit_id;
mod search_meta;
mod search_schema;
mod search_schema_version;
pub mod search_sidecar_path;
mod sidecar_storage;
mod write_search_meta;
mod writer;
pub use reader::PhraseMatches;
pub use reader::SearchReader;
pub use search_sidecar_path::search_sidecar_path;
pub use writer::SearchWriter;
#[cfg(test)]
mod corpus_test_support;
#[cfg(test)]
mod base_path_tests;
#[cfg(test)]
mod build_base_tests;
#[cfg(test)]
mod delta_path_tests;
#[cfg(test)]
mod doc_row_tests;
#[cfg(test)]
mod node_search_tokens_tests;
#[cfg(test)]
mod read_search_meta_tests;
#[cfg(test)]
mod remove_base_files_tests;
#[cfg(test)]
mod row_int_tests;
#[cfg(test)]
mod row_text_tests;
#[cfg(test)]
mod search_schema_tests;
#[cfg(test)]
mod search_sidecar_path_tests;
#[cfg(test)]
mod sidecar_storage_tests;
#[cfg(test)]
mod write_search_meta_tests;
