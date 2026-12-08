//! `SearchWriter::open`.

use std::path::Path;

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::search_writer::SearchWriter;
use crate::search::corpus::search_sidecar_path::search_sidecar_path;

impl SearchWriter {
    /// A writer for the search sidecar of the index at `db_path` (`search_sidecar_path`). It keeps no connection open
    /// and creates no sidecar or delta file: the first call that writes opens the sidecar, creating it when missing and migrating an older
    /// format (`handles`), and the first `commit` creates the delta tier's file. An existing sidecar is looked at
    /// read-only (`admit_writer_sidecar`) so that one a newer Tessera wrote is refused here.
    pub fn open(db_path: &Path) -> Result<SearchWriter, String> {
        let sidecar = search_sidecar_path(db_path);
        admit_writer_sidecar(&sidecar)?;
        Ok(SearchWriter {
            sidecar,
            handles: None,
            batch: None,
            begin_meta: None,
            pending: Vec::new(),
        })
    }
}
