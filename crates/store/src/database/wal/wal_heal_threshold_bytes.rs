//! The process-wide threshold for healing an oversized WAL at writer open.

use std::sync::LazyLock;

use super::resolve_wal_heal_bytes::resolve_wal_heal_bytes;

/// WAL heal threshold, defaulting to 64 MiB, read once per process from `CODEGRAPH_WAL_HEAL_MB`.
/// Killed writers can leave arbitrarily large WALs behind. The default is well above a healthy open's WAL
/// (a clean last close deletes it), yet small enough to reclaim that leftover disk use promptly.
pub static WAL_HEAL_THRESHOLD_BYTES: LazyLock<u64> = LazyLock::new(|| {
    resolve_wal_heal_bytes(std::env::var("CODEGRAPH_WAL_HEAL_MB").ok().as_deref())
});
