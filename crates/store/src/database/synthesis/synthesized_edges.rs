//! `synthesized_edges`: the stored edges synthesis made, with the columns a caller asks for.

use persistence_kit::{Column, RowStore, StorageRow, StoragePredicate, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::synthesis::is_synthesized::is_synthesized;

/// The `columns` of every edge whose metadata `is_synthesized`, in no particular order; `columns` must name
/// `metadata`. The query reads only rows whose metadata text contains `synthesizedBy` (a `LIKE`, a superset of the
/// synthesized ones), and `is_synthesized` keeps the edges the fork's `SYNTHESIZED_EDGE` accepts.
pub(super) fn synthesized_edges(
    rows: &dyn RowStore,
    columns: &[&str],
) -> Result<Vec<StorageRow>, StoreError> {
    let predicate = StoragePredicate::LikePattern(
        Column::new("edges", "metadata"),
        "%synthesizedBy%".to_string(),
        None,
    );
    let found = rows
        .query_projected("edges", columns, Some(&predicate), &[], None, None)
        .map_err(StoreError::Kit)?;
    Ok(found
        .into_iter()
        .filter(|row| matches!(row.get("metadata"), Some(TypedValue::Text(metadata)) if is_synthesized(metadata)))
        .collect())
}
