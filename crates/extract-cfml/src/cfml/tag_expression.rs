//! The fork's `TagExpression` (cfml-extractor.ts).

/// An expression in tag markup and the scope (function, component or file node) that owns its calls. `row` and
/// `column` are where it starts in the file (the column in UTF-16 units); `text_column` is its start column in the
/// source `tag_expression_source` builds, where it sits on the same row.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TagExpression {
    pub(crate) start_byte: usize,
    pub(crate) end_byte: usize,
    pub(crate) row: u32,
    pub(crate) column: u32,
    pub(crate) text_column: u32,
    pub(crate) scope_id: String,
}
