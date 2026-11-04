//! Derive WAL bytes only from PersistenceKit's public statistics (R-13).
//!
//! Kit `introspection.rs:64-79` defines frames as `(length - 32) / (page_size + 24)`;
//! `sqlite.rs:2004-2022` floors partial frames and stores the count's low 32 bits in an `i32`.
//! Reading those bits back unsigned is exact through 2^32 - 1 frames. A header-only WAL reports zero;
//! a torn partial frame is not counted.

use persistence_kit::StorageStats;

/// Reconstruct the header plus whole frames; missing statistics or zero frames mean zero bytes.
pub(in crate::store::database) fn kit_wal_bytes(stats: &StorageStats) -> u64 {
    let (Some(page_size), Some(frames)) = (stats.page_size, stats.wal_frame_count) else {
        return 0;
    };
    if frames == 0 {
        return 0;
    }
    32 + u64::from(frames as u32) * (u64::from(page_size as u32) + 24)
}
