//! `SearchWriter::open`.

use std::path::Path;

use super::open_writer_handles::open_writer_handles;
use super::search_writer::SearchWriter;
use crate::search::corpus::search_sidecar_path::search_sidecar_path;

impl SearchWriter {
    /// Open the search sidecar of the index at `db_path` (`search_sidecar_path`) for writing, creating its files
    /// when missing. A new sidecar holds no corpus until the first `rebuild` or `commit`; a reader treats it as
    /// absent until then. A sidecar a newer Tessera wrote is refused.
    pub fn open(db_path: &Path) -> Result<SearchWriter, String> {
        let sidecar = search_sidecar_path(db_path);
        let handles = open_writer_handles(&sidecar)?;
        Ok(SearchWriter {
            sidecar,
            handles: Some(handles),
            batch: None,
            begin_meta: None,
            pending: Vec::new(),
        })
    }
}
