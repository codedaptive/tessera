//! `SearchWriter::discard`.

use std::path::Path;

use super::search_writer::SearchWriter;
use crate::store::location::remove_database_files;
use crate::tools::search::corpus::delta_path::delta_path;
use crate::tools::search::corpus::remove_base_files::remove_base_files;
use crate::tools::search::corpus::search_sidecar_path::search_sidecar_path;

impl SearchWriter {
    /// The index at `db_path` was deleted: delete the sidecar beside it, with its `-wal` and `-shm`, the delta tier
    /// and every base tier. When that is this writer's own sidecar, its open batch is rolled back and its
    /// connections closed first; the next call opens a new, empty sidecar. The sidecar and delta files must go (the
    /// first error is returned); base files and SQLite's WAL files are best-effort, as `remove_database_files` and
    /// `remove_base_files` say.
    pub fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        let sidecar = search_sidecar_path(db_path);
        if sidecar == self.sidecar {
            self.abort_batch();
            self.handles = None;
        }
        let removed = remove_database_files(&sidecar)
            .and_then(|()| remove_database_files(&delta_path(&sidecar)));
        remove_base_files(&sidecar, None);
        removed.map_err(|err| format!("search sidecar: deleting {}: {err}", sidecar.display()))
    }
}
