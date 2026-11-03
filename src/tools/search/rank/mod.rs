//! Rank: the fork's node search (`searchNodes`, queries.ts:1777-1907) on the store and the search sidecar.
//!
//! `search_nodes` runs it in the fork's order: the candidate sources in turn (`fts_candidates`, `like_candidates`,
//! `fuzzy_candidates`, `filter_only_candidates`), the `exact_name_supplement`, then the rescoring of `scoring`. FTS
//! candidates come from the sidecar and are scored with FTS5's bm25() as the fork calls it (`bm25(nodes_fts, 0, 20,
//! 5, 1, 2)`), computed from corpus statistics and a row's tokens (`fts5_bm25`, `phrase_column_instances`) rather
//! than read from an FTS5 table. The other sources read the `NodeCatalog`, the store's catalog held in memory.

mod candidate;
mod candidate_filters;
mod candidate_filters_admits;
mod exact_name_supplement;
mod field_filters_can_match;
mod filter_only_candidates;
mod fork_bm25_weights;
mod fts5_bm25;
mod fts5_corpus_stats;
mod fts5_idf;
mod fts5_phrase_in_row;
mod fts_candidates;
mod fuzzy_candidates;
mod like_candidates;
mod node_catalog;
mod build_live_name_segments;
mod node_catalog_segment_seed_names;
mod node_catalog_segment_candidate_names;
mod node_catalog_has_lower_name;
mod node_catalog_ordered_live_ids;
mod node_fts_columns;
pub(crate) use node_fts_columns::node_fts_columns;
mod node_catalog_from_rows;
mod node_catalog_context_candidates;
#[cfg(test)]
mod node_catalog_context_candidates_tests;
mod node_catalog_refresh;
mod phrase_column_instances;
mod search_nodes;
mod search_options;
mod search_options_default;
mod search_result;
mod sqlite_like;

pub use candidate::Candidate;
pub use candidate_filters::CandidateFilters;
pub use exact_name_supplement::exact_name_supplement;
pub use field_filters_can_match::field_filters_can_match;
pub use filter_only_candidates::filter_only_candidates;
pub use fork_bm25_weights::FORK_BM25_WEIGHTS;
pub use fts5_bm25::fts5_bm25;
pub use fts5_corpus_stats::Fts5CorpusStats;
pub use fts5_idf::fts5_idf;
pub use fts5_phrase_in_row::Fts5PhraseInRow;
pub use fts_candidates::fts_candidates;
pub use fuzzy_candidates::fuzzy_candidates;
pub use like_candidates::like_candidates;
pub use node_catalog::NodeCatalog;
pub use phrase_column_instances::phrase_column_instances;
pub use search_nodes::search_nodes;
pub use search_options::SearchOptions;
pub use search_result::SearchResult;

#[cfg(test)]
mod rank_fixture;

#[cfg(test)]
mod candidate_filters_admits_tests;
#[cfg(test)]
mod exact_name_supplement_tests;
#[cfg(test)]
mod field_filters_can_match_tests;
#[cfg(test)]
mod filter_only_candidates_tests;
#[cfg(test)]
mod fts5_bm25_tests;
#[cfg(test)]
mod fts5_idf_tests;
#[cfg(test)]
mod fts_candidates_tests;
#[cfg(test)]
mod fuzzy_candidates_tests;
#[cfg(test)]
mod like_candidates_tests;
#[cfg(test)]
mod node_catalog_from_rows_tests;
#[cfg(test)]
mod node_catalog_refresh_tests;
#[cfg(test)]
mod phrase_column_instances_tests;
#[cfg(test)]
mod search_nodes_tests;
#[cfg(test)]
mod search_options_default_tests;
#[cfg(test)]
mod build_live_name_segments_tests;
#[cfg(test)]
mod node_catalog_has_lower_name_tests;
#[cfg(test)]
mod node_catalog_ordered_live_ids_tests;
#[cfg(test)]
mod node_catalog_segment_candidate_names_tests;
#[cfg(test)]
mod node_catalog_segment_seed_names_tests;
#[cfg(test)]
mod node_fts_columns_tests;
#[cfg(test)]
mod sqlite_like_tests;
