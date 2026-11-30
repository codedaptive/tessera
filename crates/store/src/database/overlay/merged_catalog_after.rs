//! `LayeredStore::merged_catalog_after`: one page of the stack's node catalog.

use super::layered_page::layered_page;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::search::CatalogNode;

impl LayeredStore {
    /// At most `limit` catalog rows above the layered row id `after`, as `layered_page` pages them: the base's rows
    /// (ids unchanged) less those at content-shadowed paths, then the overlay's (ids tagged with this layer's depth). A base
    /// row whose id the overlay holds (`ShadowedReads::replaces_node`) answers with the overlay node's columns at the
    /// base row's id, and the overlay's row of that id is left out: a single index's node write replaces a stored id
    /// in place and keeps its row id. No pin check: the caller made `shadow` with `shadowed_reads`, which ran it.
    pub(in crate::database) fn merged_catalog_after(
        &self,
        shadow: &ShadowedReads,
        after: i64,
        limit: usize,
    ) -> Result<Vec<CatalogNode>, StoreError> {
        layered_page(
            self.depth,
            after,
            limit,
            |after, limit| base_page(self, shadow, after, limit),
            |after, limit| own_page(self, shadow, after, limit),
            |row: &CatalogNode| shadow.hides_node(&row.id),
        )
    }
}

/// One base catalog page, each replaced row carrying the overlay node's columns.
fn base_page(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    after: i64,
    limit: usize,
) -> Result<Vec<CatalogNode>, StoreError> {
    let mut page = layer.base.node_catalog_after(after, limit)?;
    for row in page.iter_mut().filter(|row| shadow.replaces_node(&row.id)) {
        if let Some(node) = layer.overlay.node_by_id(&row.id)? {
            *row = CatalogNode {
                row_id: row.row_id,
                id: node.id,
                name: node.name,
                qualified_name: node.qualified_name,
                kind: node.kind,
                language: node.language,
                file_path: node.file_path,
            };
        }
    }
    Ok(page)
}

/// At most `limit` of the overlay's own catalog rows above its row id `after`, with their overlay row ids, paged
/// through the rows that answer in a base row's place.
fn own_page(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    after: i64,
    limit: usize,
) -> Result<Vec<CatalogNode>, StoreError> {
    let mut own = Vec::new();
    let mut cursor = after;
    while own.len() < limit {
        let page = layer.overlay.node_catalog_after(cursor, limit)?;
        let Some(last) = page.last() else { break };
        cursor = last.row_id;
        let exhausted = page.len() < limit;
        own.extend(page.into_iter().filter(|row| !shadow.replaces_node(&row.id)));
        if exhausted {
            break;
        }
    }
    own.truncate(limit);
    Ok(own)
}
