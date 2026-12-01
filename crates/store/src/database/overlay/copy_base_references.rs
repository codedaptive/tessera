//! `copy_base_references`: move base references into the overlay, where a write can change them.

use std::collections::HashMap;

use persistence_kit::{RowStore, TypedValue};

use ::shared::UnresolvedReference;

use super::hide_base_reference::hide_base_reference;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::writes::parked_values::parked_values;
use crate::database::writes::reference_values::reference_values;

/// On `rows` (the caller's overlay transaction), write each of `references` (base rows) into the overlay's
/// `unresolved_refs`, parked when `parked` says so (`parked_values`, as `park_references_by_key` writes them) and
/// pending otherwise, and hide its key in the base (`hide_base_reference`). Each copy records its `copy_ordinal`: its
/// index among the rows of its key in `references`, which `in_place_pairs` reads as the index of the base row it
/// answers for. So `references` must hold every visible base row of each key it names, each key's rows in the base's
/// `references_from` order: a key hides every base row of it, so a row left out disappears, and a row out of order
/// answers in another's place. Returns the rows written.
pub(in crate::database) fn copy_base_references(
    rows: &dyn RowStore,
    references: &[UnresolvedReference],
    parked: impl Fn(&UnresolvedReference) -> bool,
) -> Result<usize, StoreError> {
    let mut ordinals: HashMap<ReferenceKey, i64> = HashMap::new();
    for reference in references {
        let key = ReferenceKey::from(reference);
        let ordinal = ordinals.entry(key.clone()).or_insert(0);
        let mut values = reference_values(reference)?;
        if parked(reference) {
            values.extend(parked_values(&reference.reference_name, reference.reference_kind));
        }
        values.insert("copy_ordinal".to_string(), TypedValue::Int(*ordinal));
        *ordinal += 1;
        rows.insert("unresolved_refs", values).map_err(StoreError::Kit)?;
        hide_base_reference(rows, &key)?;
    }
    Ok(references.len())
}
