//! `Store::wal_size_bytes`: the WAL size as PersistenceKit reports it.

use crate::store::database::base::store::Store;

use super::storage_wal_bytes::storage_wal_bytes;

impl Store {
    /// The WAL size as the Kit reports it, reconstructed from whole frames and page size.
    /// Missing statistics or a statistics error mean zero; a header-only WAL also reports zero.
    pub fn wal_size_bytes(&self) -> u64 {
        storage_wal_bytes(&self.lock_connection().storage)
    }
}
