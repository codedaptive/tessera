//! `reference_key_rows`: the `unresolved_refs` rows a reference key names.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::database::keys::ReferenceKey;
use crate::database::query::text_eq::text_eq;

/// The `unresolved_refs` rows with `key`'s columns, as `unresolved_reference_to_columns` stores them. The table has
/// no unique constraint on them (S-120), so this matches every identical duplicate row.
pub(in crate::database) fn reference_key_rows(key: &ReferenceKey) -> StoragePredicate {
    StoragePredicate::And(vec![
        text_eq("unresolved_refs", "from_node_id", &key.from_node_id),
        text_eq("unresolved_refs", "reference_name", &key.reference_name),
        text_eq("unresolved_refs", "reference_kind", key.reference_kind.as_str()),
        StoragePredicate::Eq(Column::new("unresolved_refs", "line"), TypedValue::Int(i64::from(key.line))),
        StoragePredicate::Eq(Column::new("unresolved_refs", "col"), TypedValue::Int(i64::from(key.col))),
    ])
}
