//! `hide_base_reference`: record that the overlay hides a base reference key.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use super::insert_or_ignore::insert_or_ignore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

/// Insert-or-ignore the `reference_overrides` row of `key` on `rows` (the caller's overlay transaction), its columns
/// as `unresolved_refs` stores them. It hides every base row of the key: identical duplicates go together (S-120).
/// Returns whether a row was inserted.
pub(in crate::database) fn hide_base_reference(rows: &dyn RowStore, key: &ReferenceKey) -> Result<bool, StoreError> {
    let values = BTreeMap::from([
        ("from_node_id".to_string(), TypedValue::Text(key.from_node_id.clone())),
        ("reference_name".to_string(), TypedValue::Text(key.reference_name.clone())),
        ("reference_kind".to_string(), TypedValue::Text(key.reference_kind.as_str().to_string())),
        ("line".to_string(), TypedValue::Int(i64::from(key.line))),
        ("col".to_string(), TypedValue::Int(i64::from(key.col))),
    ]);
    insert_or_ignore(rows, "reference_overrides", values)
}
