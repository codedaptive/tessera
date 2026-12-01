//! `EdgeKey`: an edge named by the edges table's unique key.

use ::shared::EdgeKind;

/// The edges table's unique key `(source, target, kind, line, col)`: the identity an edge keeps across layers, where
/// a row id names a row in one database only. On the overlay write handle a layered edge id names an edge, and the
/// handle turns it into its key. An absent `line` or `col` matches the row stored with `ABSENT_COORDINATE`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EdgeKey {
    pub source: String,
    pub target: String,
    pub kind: EdgeKind,
    pub line: Option<u32>,
    pub col: Option<u32>,
}
