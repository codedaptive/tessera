//! `MissingSymbols`: which of `IndexHealth`'s lists a file whose symbols are missing belongs to.

/// The `IndexHealth` list a file belongs to: `needs_reindex` or `parse_errors`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingSymbols {
    /// `IndexHealth::needs_reindex`: stored while its grammar could not load, or stored with no nodes and an empty
    /// errors list (`errors` `None` or `[]`), unless a file-level language.
    NeedsReindex,
    /// `IndexHealth::parse_errors`: a `parse_error` entry, with or without nodes; with no nodes, any error-severity
    /// entry. Never a file-level language with no nodes.
    ParseErrors,
}
