//! `ABSENT_COORDINATE`: how an edge without a line or column is stored.

/// The value `edges.line` and `edges.col` hold for an edge without that coordinate. The columns are NOT NULL, so
/// the table's unique constraint on `(source, target, kind, line, col)` folds coordinate-less edges together:
/// SQLite treats every NULL as distinct, and PersistenceKit cannot declare the fork's `IFNULL(line, -1)` expression
/// index. A coordinate is a `u32`, so -1 is never a real one.
pub const ABSENT_COORDINATE: i64 = -1;
