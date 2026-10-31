//! `WatchSyncOptions`' default.

use super::WatchSyncOptions;
use crate::sync::WatchOptions;

impl Default for WatchSyncOptions {
    /// The watcher's defaults, the metadata guard switched on for Windows only (it takes effect once a record
    /// lookup is given; there is none by default), no callbacks.
    fn default() -> WatchSyncOptions {
        WatchSyncOptions {
            watch: WatchOptions::default(),
            indexed_record: None,
            metadata_guard: cfg!(windows),
            on_synced: None,
            on_sync_error: None,
        }
    }
}
