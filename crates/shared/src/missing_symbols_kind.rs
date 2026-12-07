//! `MissingSymbols`: which of `IndexHealth`'s lists a file whose symbols are missing belongs to. It has no behaviour,
//! so no sibling test; `missing_symbols_tests.rs` proves which value each file gets.

/// The `IndexHealth` list a file belongs to: `needs_reindex` or `parse_errors`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingSymbols {
    /// `IndexHealth::needs_reindex`: stored while its grammar could not load, or stored with no nodes and no error.
    NeedsReindex,
    /// `IndexHealth::parse_errors`: a recorded parse error, with or without nodes.
    ParseErrors,
}
