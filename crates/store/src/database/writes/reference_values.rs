//! `reference_values`: an unresolved reference as the values of an `unresolved_refs` row.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use ::shared::UnresolvedReference;
use crate::database::base::store_error::StoreError;
use crate::reference_tail::member_tail;
use crate::row::storage_values;
use crate::row::unresolved_reference_to_columns;

/// `unresolved_reference_to_columns` plus `member_tail`. `id`, `status`, `name_tail` and `module_parked` are left to
/// the database: a new reference is pending and parked under nothing.
pub(in crate::store::database) fn reference_values(
    reference: &UnresolvedReference,
) -> Result<BTreeMap<String, TypedValue>, StoreError> {
    let columns = unresolved_reference_to_columns(reference).map_err(StoreError::Row)?;
    let mut values = storage_values(columns);
    values.insert(
        "member_tail".to_string(),
        TypedValue::Text(member_tail(&reference.reference_name).to_string()),
    );
    Ok(values)
}
