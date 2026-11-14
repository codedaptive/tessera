//! `hide_base_edge`: record that the overlay hides a base edge.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use super::insert_or_ignore::insert_or_ignore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::row::ABSENT_COORDINATE;

/// Insert-or-ignore the `edge_overrides` row of `key` on `rows` (the caller's overlay transaction), its columns as
/// the `edges` key stores them (an absent coordinate as `ABSENT_COORDINATE`). Returns whether a row was inserted.
pub(in crate::database) fn hide_base_edge(rows: &dyn RowStore, key: &EdgeKey) -> Result<bool, StoreError> {
    let coordinate = |value: Option<u32>| TypedValue::Int(value.map_or(ABSENT_COORDINATE, i64::from));
    let values = BTreeMap::from([
        ("source".to_string(), TypedValue::Text(key.source.clone())),
        ("target".to_string(), TypedValue::Text(key.target.clone())),
        ("kind".to_string(), TypedValue::Text(key.kind.as_str().to_string())),
        ("line".to_string(), coordinate(key.line)),
        ("col".to_string(), coordinate(key.col)),
    ]);
    insert_or_ignore(rows, "edge_overrides", values)
}
