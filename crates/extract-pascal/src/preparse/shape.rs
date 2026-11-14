//! `Shape`: the fork's SHAPE_NONE, SHAPE_STATEMENTS, SHAPE_STATEMENTS_SEMI and SHAPE_EMPTY (pascal-preparse.ts:684).

/// What a conditional's branch holds, as `statements_shape` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    NotStatements,
    Statements,
    /// Statements ending with `;`.
    StatementsSemi,
    /// No code at all.
    Empty,
}
