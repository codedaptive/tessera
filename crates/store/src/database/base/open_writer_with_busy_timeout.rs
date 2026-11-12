//! `Store::open_writer_with_busy_timeout`: open the index as the writer, waiting at most a given time for the lock.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use persistence_kit::Storage;

use crate::database::base::connection::Connection;
use crate::database::base::kit_error::kit_error;
use crate::database::base::kit_storage::kit_storage;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::backfill_search_counts::backfill_search_counts;
use crate::database::search_counts::search_counts_pending_key::SEARCH_COUNTS_PENDING_KEY;
use crate::database::wal::storage_wal_bytes::storage_wal_bytes;
use crate::database::wal::wal_heal_thread::WalHealThread;
use crate::database::wal::WAL_HEAL_THRESHOLD_BYTES;
use crate::schema::store_schema;
use crate::schema::STORE_KIT_ID;
use crate::schema::STORE_SCHEMA_VERSION;

impl Store {
    /// Open the index at `path` for writing, creating the file and its folder when missing, with SQLite's busy
    /// timeout set to `busy_timeout`: how long this open and every later call wait for a lock another connection
    /// holds before failing with an error whose `StoreError::is_busy` is true. A caller that retries with its own
    /// backoff passes a short one; `Store::open_writer` passes 30 s. The connection a failed `COMMIT` makes the
    /// store open again (`Store::reconnect`) gets the same timeout.
    ///
    /// A file recorded at a version above `STORE_SCHEMA_VERSION` (a newer Tessera wrote it) is refused with
    /// `StoreError::SchemaVersion` before PersistenceKit's `open` runs, so this version's tables are never written
    /// into it. Otherwise the Kit's `open` creates the store's tables and indexes, replays any pending migrations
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
        let busy_timeout_secs = busy_timeout.as_secs_f64();
        let storage = kit_storage(path, busy_timeout_secs)?;
        let version = || {
            storage
                .current_schema_version_for(STORE_KIT_ID)
                .map_err(StoreError::Kit)
        };
        let recorded = version()?;
        if recorded > STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion {
                found: recorded,
                expected: STORE_SCHEMA_VERSION,
            });
        }
        storage
            .open(&store_schema())
            .map_err(|err| kit_error(err, path))?;
        let found = version()?;
        if found != STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion {
                found,
                expected: STORE_SCHEMA_VERSION,
            });
        }
        let mut store = Store {
            connection: Mutex::new(Connection {
                rows: storage.row_store(),
                storage,
            }),
            path: path.to_path_buf(),
            writable: true,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            busy_timeout_secs,
            wal_heal: WalHealThread::idle(),
        };
        if store.metadata(SEARCH_COUNTS_PENDING_KEY)?.is_some() {
            store.write_transaction(backfill_search_counts)?;
        }
        let wal_bytes = storage_wal_bytes(&store.lock_connection().storage);
        store.wal_heal = WalHealThread::start(path, *WAL_HEAL_THRESHOLD_BYTES, wal_bytes);
        Ok(store)
    }
}
