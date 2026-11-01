//! `Store::all_files`: every file record.

use crate::shared::FileRecord;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::ascending::ascending;
use crate::store::database::query::query_mapped::query_mapped;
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
