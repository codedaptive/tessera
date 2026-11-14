//! `Store::open_writer_with_busy_timeout`: open the index as the writer, waiting at most a given time for the lock.

use std::path::Path;
use std::time::Duration;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// Open the index at `path` for writing, creating the file and its folder when missing, with SQLite's busy
    /// timeout set to `busy_timeout`: how long this open and every later call wait for a lock another connection
    /// holds before failing with an error whose `StoreError::is_busy` is true. A caller that retries with its own
    /// backoff passes a short one; `Store::open_writer` passes 30 s. The connection a failed `COMMIT` makes the
    /// store open again (`Store::reconnect`) gets the same timeout.
    ///
    /// A file recorded at a version above `STORE_SCHEMA_VERSION` (a newer Tessera wrote it) is refused with
    /// `StoreError::SchemaVersion` before PersistenceKit's `open` runs, so this version's tables are never written
    /// into it. A file whose `LAYER_KIND_KEY` is `LAYER_KIND_OVERLAY` is then refused with
    /// `StoreError::OverlayNeedsBase`, also before the Kit's `open`: an overlay opens only as a `LayeredStore` over
    /// its base. Otherwise the Kit's `open` creates the store's tables and indexes, replays any pending migrations
    /// and records the version.
    ///
    /// After both version checks and the Kit open succeed, one primary-key read looks for `search_counts_pending`
    /// (set by the version 3 migration on an index with nodes). Only when it is set, `backfill_search_counts` builds
    /// every node's BM25 counts and clears the flag in one `Store::write_transaction`, which moves the revision and
    /// the content revision; an open without the flag moves neither. A failed read or backfill fails this open and
    /// leaves the flag, so the next open retries.
    ///
    /// Then one Kit stats call measures the WAL on the writer's own connection (extra PRAGMA reads and a WAL
    /// metadata lookup; an error is a missed heal). An oversized WAL can start an off-thread heal: the Kit's
    /// `perform_maintenance`, cancelled before VACUUM after its TRUNCATE checkpoint phase. Concurrent opens with
    /// equal paths share a heal of up to three passes; close or drop joins the worker if one started.
    /// Contention or a maintenance refusal never fails this open. `journal_size_limit` remains unset (Kit issue 18).
    pub fn open_writer_with_busy_timeout(
        path: &Path,
        busy_timeout: Duration,
    ) -> Result<Store, StoreError> {
        Store::open_layer_writer(path, busy_timeout, false)
    }
}
