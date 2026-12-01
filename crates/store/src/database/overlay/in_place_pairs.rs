//! `in_place_pairs`: the overlay's copies of one reference key paired with the base rows they answer for.

use std::collections::BTreeMap;

use persistence_kit::RowStore;

use ::shared::UnresolvedReference;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::writes::reference_key_rows::reference_key_rows;
use crate::row::{RowError, SqlValue};

/// `(overlay row id, base row id)` for each overlay row of `key`, read on `rows` in row id order, that is a copy of a
/// base row (its `copy_ordinal` is set, by `copy_base_references`): the copy answers for the base row at that ordinal among
/// `base`'s rows of `key` in `references_from` order, while `shadow` does not hide that row's node. An overlay row
/// without an ordinal is the overlay's own and keeps its own id; a copy since deleted leaves its base row plainly
/// hidden and the other copies paired as they were. A key the overlay holds no copy of reads nothing from `base`.
/// `rows` is the overlay's connection, or the caller's overlay transaction, whose uncommitted rows it then sees.
pub(in crate::database) fn in_place_pairs(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    key: &ReferenceKey,
) -> Result<Vec<(i64, i64)>, StoreError> {
    let order = ascending("unresolved_refs", &["id"]);
    let copies: Vec<(i64, usize)> = query_mapped(rows, "unresolved_refs", Some(&reference_key_rows(key)), &order, None, copy_of)?
        .into_iter()
        .flatten()
        .collect();
    if copies.is_empty() {
        return Ok(Vec::new());
    }
    let group: Vec<UnresolvedReference> = base
        .references_from(&key.from_node_id, &[key.reference_kind])?
        .into_iter()
        .filter(|reference| ReferenceKey::from(reference) == *key)
        .collect();
    Ok(copies
        .into_iter()
        .filter_map(|(local, ordinal)| {
            let replaced = group.get(ordinal).filter(|row| !shadow.hides_node(&row.from_node_id))?;
            Some((local, replaced.row_id?))
        })
        .collect())
}

/// `(row id, ordinal)` of a copy row, or `None` for a row the overlay wrote itself.
fn copy_of(row: &BTreeMap<String, SqlValue>) -> Result<Option<(i64, usize)>, RowError> {
    let integer = |column: &str| match row.get(column) {
        Some(SqlValue::Integer(value)) => Some(*value),
        _ => None,
    };
    Ok(integer("id").zip(integer("copy_ordinal").and_then(|ordinal| usize::try_from(ordinal).ok())))
}
