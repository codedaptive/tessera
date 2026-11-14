//! `PagedRow`: a row a row-id-ordered read pages by, with its two implementations.

use ::shared::UnresolvedReference;

use crate::database::search::CatalogNode;

/// A row a paged read hands out, with the row id its next page continues after.
pub(in crate::database) trait PagedRow {
    fn row_id(&self) -> i64;
    fn set_row_id(&mut self, id: i64);
}

impl PagedRow for CatalogNode {
    fn row_id(&self) -> i64 {
        self.row_id
    }

    fn set_row_id(&mut self, id: i64) {
        self.row_id = id;
    }
}

/// A pending reference is read with its `id`, so `row_id` is always set; an unset one reads as 0.
impl PagedRow for UnresolvedReference {
    fn row_id(&self) -> i64 {
        self.row_id.unwrap_or(0)
    }

    fn set_row_id(&mut self, id: i64) {
        self.row_id = Some(id);
    }
}
