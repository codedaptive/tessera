//! Corpus: the search sidecar, the storage half of node search (design note `search-core-design.md`, section 2).
//!
//! The sidecar holds, beside the index, which nodes contain which FTS5 tokens, as CorpusKit posting lists, and the
//! corpus totals FTS5's bm25() needs. Its files, all in WAL mode:
//! - `tessera-search.db` (`search_sidecar_path`): the Tessera tables (`search_schema`): the term list, one row per
//!   node with its file, length and tier, and the totals, generations and store revision stamp (`SearchMeta`);
//! - `tessera-search-base-<generation>.db` (`base_path`): the Kit's postings of every node at the last rebuild,
//!   written in one pass and never edited;
//! - `tessera-search-delta.db` (`delta_path`): the Kit's postings of the nodes synced since then.
//!
//! `SearchWriter` (`writer`) is the builder's (it implements `crate::sync::SearchSink`); `SearchReader` (`reader`)
//! is the server's. The reader answers which nodes match a phrase's tokens; ranking them is `rank`'s. The pieces both
//! halves use (file names, the schema, the meta row, a node's tokens, the padding, building a base) stay here.

mod add_terms;
mod base_path;
mod base_prefix;
mod build_base;
mod delta_path;
mod doc_row;
mod doc_tier;
mod match_parameters;
mod node_search_tokens;
mod oldest_readable_search_schema_version;
mod pad_item;
mod pads_for;
mod read_search_meta;
mod reader;
mod remove_base_files;
mod row_int;
mod row_text;
mod search_kit_id;
mod search_meta;
mod search_schema;
mod search_schema_version;
mod search_sidecar_path;
mod sidecar_storage;
mod write_search_meta;
mod writer;

pub use reader::{PhraseMatches, SearchReader};
pub use search_sidecar_path::search_sidecar_path;
pub use writer::SearchWriter;

#[cfg(test)]
mod corpus_test_support;

#[cfg(test)]
mod add_terms_tests;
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
mod pad_item_tests;
#[cfg(test)]
mod pads_for_tests;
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
