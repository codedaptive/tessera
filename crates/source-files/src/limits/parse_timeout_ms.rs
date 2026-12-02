//! `parse_timeout_ms`: the base indexing parse timeout this process runs with.
//!
//! No sibling test: this file only reads the environment, which a unit test may not touch; the pure part,
//! `resolve_parse_timeout_ms`, is tested in `resolve_parse_timeout_ms_tests.rs`.

use super::resolve_parse_timeout_ms;

/// The base per-parse timeout from the `CODEGRAPH_PARSE_TIMEOUT_MS` environment variable, through
/// `resolve_parse_timeout_ms`; a value that is not UTF-8 counts as unset. This is the one place the lane reads the
/// variable. The fork reads it inside `indexParseBudgetMs`; callers here compute that budget as
/// `resolve_parse_budget_ms(parse_timeout_ms(), utf16_len)`.
pub fn parse_timeout_ms() -> u32 {
    resolve_parse_timeout_ms(std::env::var("CODEGRAPH_PARSE_TIMEOUT_MS").ok().as_deref())
}
