//! `Store::all_files`: every file record.

use super::ascending::ascending;
use super::query_mapped::query_mapped;
use super::store::Store;
use super::store_error::StoreError;
use crate::shared::FileRecord;
use crate::store::row::file_record_from_row;

impl Store {
    /// Every file record, ordered by path (the fork's `getAllFiles`).
    pub fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        let order = ascending("files", &["path"]);
        query_mapped(
            self.rows().as_ref(),
            "files",
            None,
            &order,
            None,
            file_record_from_row,
        )
    }
}
