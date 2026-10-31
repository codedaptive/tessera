//! Search: the fork's `src/search/` and the scoring of `searchNodes` (queries.ts), as pure functions.
//!
//! `query` parses a query into filters and text, `scoring` holds the ranking terms and a candidate's final score,
//! `segments` splits identifiers into prose words, `paths` finds the file paths an explore query names. All count
//! lengths and split on whitespace as JavaScript does (`js_length`, `is_js_whitespace`), so thresholds give the
//! fork's answers.

mod is_js_whitespace;
mod js_length;
pub mod paths;
pub mod query;
pub mod scoring;
pub mod segments;

pub use is_js_whitespace::is_js_whitespace;
pub use js_length::js_length;

#[cfg(test)]
mod is_js_whitespace_tests;
#[cfg(test)]
mod js_length_tests;
