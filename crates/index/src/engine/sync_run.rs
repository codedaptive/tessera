//! `SyncRun`: what every step of one sync reads.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use crate::store::Store;
use crate::sync::IndexOptions;

/// The fixed inputs of one sync, passed to its steps together.
pub(super) struct SyncRun<'a> {
    pub(super) root: &'a Path,
    pub(super) store: &'a Store,
    pub(super) options: &'a IndexOptions<'a>,
    /// The clock reading every record and node written by this sync gets, and the metadata rows' stamp.
    pub(super) indexed_at: i64,
    pub(super) cancel: Option<&'a AtomicBool>,
    /// When the sync began, before its walk or its store lookups: the start of `scan_ms` and `total_ms`.
    pub(super) started: Instant,
}
