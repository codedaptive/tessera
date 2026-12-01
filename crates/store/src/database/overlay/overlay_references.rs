//! `overlay_references`: references renumbered from layered row ids to the overlay rows they name.

use std::collections::HashMap;

use ::shared::UnresolvedReference;

/// Each of `references` with its `row_id` replaced by the overlay row id `locals` (layered id -> overlay row id, as
/// `overlay_reference_ids` answers) maps it to, or `None` when it has no row id or `locals` has none for it, so
/// `park_reference_rows` skips it. Order and repeats are kept.
pub(in crate::database) fn overlay_references(
    references: &[UnresolvedReference],
    locals: &HashMap<i64, i64>,
) -> Vec<UnresolvedReference> {
    references
        .iter()
        .map(|reference| UnresolvedReference {
            row_id: reference.row_id.and_then(|id| locals.get(&id).copied()),
            ..reference.clone()
        })
        .collect()
}
