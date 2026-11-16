//! Inline read-only status counts on the caller's thread and existing connection.

use std::path::Path;

use super::count_change_core::count_change_core;
use super::PendingChangeCounts;
use ::source_files::ScanConfig;
use ::store::Store;
use ::store::StoreError;

/// Count added, modified and removed files using discovery settings and full content hashes. A discovered file lost
/// before its read is removed when indexed; one whose read fails otherwise is skipped; indexed files absent from
/// discovery are removed. Reads the caller's connection directly: no database reopen, worker, deadline, registry or
/// concurrency slot, and Store errors are unchanged.
/// No index records are written or healed; SQLite may still create WAL/shared-memory files.
pub fn count_changes_since_index(
    root: &Path,
    store: &Store,
    scan: &ScanConfig,
) -> Result<PendingChangeCounts, StoreError> {
    count_change_core(root, store, scan, |_| Ok(()))
}

#[cfg(test)]
pub(super) fn count_changes_since_index_with_phases(
    root: &Path,
    store: &Store,
    scan: &ScanConfig,
    hook: super::measurement_phase::PhaseHook,
) -> Result<PendingChangeCounts, StoreError> {
    let stop = super::measurement_stop::MeasurementStop::default();
    count_change_core(root, store, scan, |phase| {
        super::measurement_phase::observe(phase, &stop, &Some(hook.clone()));
        Ok(())
    })
}
