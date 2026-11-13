//! `ReferenceKey`: a reference named by its identifying columns.

use ::shared::ReferenceKind;

/// The `unresolved_refs` columns that identify a reference: `(from_node_id, reference_name, reference_kind, line,
/// col)`. The table has no unique constraint on them (S-120), so identical duplicate rows can exist, and a key
/// matches every one of them together.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReferenceKey {
    pub from_node_id: String,
    pub reference_name: String,
    pub reference_kind: ReferenceKind,
    pub line: u32,
    pub col: u32,
}
