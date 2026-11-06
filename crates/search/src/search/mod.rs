//! search's modules from the sync lane.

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
pub mod tokenize;
pub use is_js_whitespace::is_js_whitespace;
pub use js_length::js_length;
#[cfg(test)]
mod is_js_whitespace_tests;
#[cfg(test)]
mod js_length_tests;
