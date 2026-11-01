//! Rank: FTS5's bm25() as the fork calls it (`bm25(nodes_fts, 0, 20, 5, 1, 2)`), computed from corpus statistics
//! and a row's tokens rather than read from an FTS5 table, so the search index can score candidates exactly as the
//! fork's FTS5 query does. `fts5_bm25` is the score; `phrase_column_instances` counts a phrase in a row's columns.

mod fork_bm25_weights;
mod fts5_bm25;
mod fts5_corpus_stats;
mod fts5_idf;
mod fts5_phrase_in_row;
mod phrase_column_instances;

pub use fork_bm25_weights::FORK_BM25_WEIGHTS;
pub use fts5_bm25::fts5_bm25;
pub use fts5_corpus_stats::Fts5CorpusStats;
pub use fts5_idf::fts5_idf;
pub use fts5_phrase_in_row::Fts5PhraseInRow;
pub use phrase_column_instances::phrase_column_instances;

#[cfg(test)]
mod fts5_bm25_tests;
#[cfg(test)]
mod fts5_idf_tests;
#[cfg(test)]
mod phrase_column_instances_tests;
