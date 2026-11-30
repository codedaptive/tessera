//! `drop_merged_file`: delete one path's rows from the merged view of an overlay over its base.

use persistence_kit::RowStore;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::tombstone_path::tombstone_path;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::writes::delete_rows_of_file::delete_rows_of_file;

/// On `rows` (the caller's overlay transaction), what a single index's `delete_rows_of_file` does to `path`, over a
/// base of which `shadow` hides what the overlay hides so far. The overlay's own rows of the path go
/// (`delete_rows_of_file`). The base's nodes there whose row the merged view still shows (none at a path `shadow`
/// content-shadows already, `ShadowedReads::hides_content`; a stat path's base nodes are still shown) are hidden by
/// the path's content shadow (its tombstone, or the caller's `shadow_with_paths` when `held`), and with them their
/// edges and references in the base; the overlay's edges from or to those nodes and its references from them are
/// deleted, as the single index's delete removes them. A base node there whose row an
/// overlay node of the same id replaced is left alone: the merged view has that node at the overlay's path, as a
/// single index has it at the path it was last written at. Unless `held` (the batch written next holds a content
/// `files` row for the path, which content-shadows it), a path the base has rows at, or one already shadowed (whose
/// overlay `files` row is gone now), is tombstoned; the tombstone keeps the path content-shadowed even when a
/// same-hash `files` row is written there after it (`stat_paths`). Returns the nodes the merged view had at the
/// path, as the single index's count.
pub(in crate::database) fn drop_merged_file(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    path: &str,
    held: bool,
) -> Result<usize, StoreError> {
    let shadowed = shadow.hides_path(path);
    let base_ids: Vec<String> = if shadow.hides_content(path) {
        Vec::new()
    } else {
        base.nodes_by_file(path)?.into_iter().map(|node| node.id).filter(|id| !shadow.hides_node_row(id)).collect()
    };
    let ids: Vec<&str> = base_ids.iter().map(String::as_str).collect();
    for (table, column) in [("edges", "source"), ("edges", "target"), ("unresolved_refs", "from_node_id")] {
        for predicate in text_in_chunks(table, column, &ids) {
            rows.delete(table, &predicate).map_err(StoreError::Kit)?;
        }
    }
    let deleted = delete_rows_of_file(rows, path)? + ids.len();
    if !held && (shadowed || !ids.is_empty() || base.file_by_path(path)?.is_some()) {
        tombstone_path(rows, path)?;
    }
    Ok(deleted)
}
