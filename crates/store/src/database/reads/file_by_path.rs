//! `Store::file_by_path`: one file record.

use ::shared::FileRecord;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::layered::FileReads;
use crate::row::file_record_from_row;

impl Store {
    /// The record of the file at `path`, or `None` (the fork's `getFileByPath`; the primary key).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::file_by_path(layer, path);
        }
        let predicate = text_eq("files", "path", path);
        let rows = self.rows();
        let rows = rows.as_ref();
        let found = query_mapped(
            rows,
            "files",
            Some(&predicate),
            &[],
            Some(1),
            file_record_from_row,
        )?;
        Ok(found.into_iter().next())
    }
}
