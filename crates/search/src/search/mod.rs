//! Search: the fork's `src/search/` and the scoring of `searchNodes` (queries.ts), as pure functions.
//!
//! `query` parses a query into filters and text, `scoring` holds the ranking terms and a candidate's final score,
//! `segments` splits identifiers into prose words, `paths` finds the file paths an explore query names. All count
//! lengths and split on whitespace as JavaScript does (`js_length`, `is_js_whitespace`), so thresholds give the
//! fork's answers. The `fts_tokens` crate is FTS5's unicode61 tokenizer, so the search index holds the tokens the
//! fork's FTS5 table does, and `rank` scores a row with FTS5's bm25() from corpus statistics. `corpus` is the search
//! sidecar beside the index that holds those tokens' posting lists: its writer (the builder's) and its reader (the
//! server's).

pub mod search_sink;
pub use search_sink::SearchSink;

pub mod corpus;
pub mod is_js_whitespace;
pub mod js_length;
pub mod paths;
pub mod query;
pub mod rank;
pub mod scoring;
pub mod segments;
pub use is_js_whitespace::is_js_whitespace;
pub use js_length::js_length;
#[cfg(test)]
mod is_js_whitespace_tests;
#[cfg(test)]
mod js_length_tests;
#[cfg(test)]
mod search_sink_tests;
