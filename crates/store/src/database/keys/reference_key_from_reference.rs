//! `ReferenceKey` from `&UnresolvedReference`: a reference's identifying columns.

use ::shared::UnresolvedReference;

use super::reference_key::ReferenceKey;

impl From<&UnresolvedReference> for ReferenceKey {
    /// The key columns of `reference`; its row id, candidates, file path and language are not part of the key.
    fn from(reference: &UnresolvedReference) -> Self {
        ReferenceKey {
            from_node_id: reference.from_node_id.clone(),
            reference_name: reference.reference_name.clone(),
            reference_kind: reference.reference_kind,
            line: reference.line,
            col: reference.column,
        }
    }
}
