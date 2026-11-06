//! `EsImport`: one `import ... from '...'` statement found in source text.

/// A matched ES import statement: where it starts, what it binds and the module it names.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct EsImport {
    /// Byte offset of the `import` keyword.
    pub start: usize,
    /// Byte offset after the statement's closing quote.
    pub end: usize,
    pub default: Option<String>,
    /// The text inside `{ ... }`, as written.
    pub named: Option<String>,
    /// The `ns` of `* as ns`.
    pub namespace: Option<String>,
    pub source: String,
}
