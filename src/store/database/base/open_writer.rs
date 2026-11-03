//! `Store::open_writer`: open or create the index as the one writer.

use std::path::Path;
use std::time::Duration;

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;

/// How long the writer waits for SQLite's lock. Only another writer holds it for long, and the builder is the only
/// writer, so a long wait is a stuck process, not contention.
pub(in crate::store::database) const WRITER_BUSY_TIMEOUT_SECS: f64 = 30.0;

impl Store {
    /// Open the index at `path` for writing, creating the file and its folder when missing, waiting up to
    /// `WRITER_BUSY_TIMEOUT_SECS` (30 s) for SQLite's lock. Everything else is
    /// `Store::open_writer_with_busy_timeout`.
    pub fn open_writer(path: &Path) -> Result<Store, StoreError> {
        Store::open_writer_with_busy_timeout(
            path,
            Duration::from_secs_f64(WRITER_BUSY_TIMEOUT_SECS),
        )
    }
}
