//! `node_values`: a node as the values of a `nodes` row.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::store_error::StoreError;
use crate::shared::Node;
use crate::store::row::{node_to_columns, storage_values};

/// `node_to_columns` plus `name_lower`, the name with ASCII letters lowered (the fork's SQLite `lower()` folds ASCII
/// only; ruling S-4).
pub(super) fn node_values(node: &Node) -> Result<BTreeMap<String, TypedValue>, StoreError> {
    let mut values = storage_values(node_to_columns(node).map_err(StoreError::Row)?);
    values.insert(
        "name_lower".to_string(),
        TypedValue::Text(node.name.to_ascii_lowercase()),
    );
    Ok(values)
}
