//! Read the WAL size through PersistenceKit's introspection surface, without directly reading its files.

use std::time::{SystemTime, UNIX_EPOCH};

use persistence_kit::{SqliteStorage, StorageIntrospection};

use super::kit_wal_bytes::kit_wal_bytes;

/// The WAL bytes the Kit reports. A statistics error is zero: a missed heal the next open retries.
pub(in crate::store::database) fn storage_wal_bytes(storage: &SqliteStorage) -> u64 {
    storage
        .stats(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        }))
        .map_or(0, |stats| kit_wal_bytes(&stats))
}
