//! `Store::all_files`: every file record.

use ::shared::FileRecord;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::layered::FileReads;
use crate::row::file_record_from_row;

impl Store {
    /// Every file record, ordered by path (the fork's `getAllFiles`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::all_files(layer);
        }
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
