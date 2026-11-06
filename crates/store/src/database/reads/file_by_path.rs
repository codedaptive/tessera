//! `Store::file_by_path`: one file record.

use ::shared::FileRecord;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::file_record_from_row;

impl Store {
    /// The record of the file at `path`, or `None` (the fork's `getFileByPath`; the primary key).
    pub fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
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
