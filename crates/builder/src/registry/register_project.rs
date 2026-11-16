//! Registering a root (fork 4fdda779 project-registry.ts:261-283).

use super::{
    merge_record, now_iso::now_iso, parse_record, record_lock_wait::LOCK_WAIT, record_path,
    with_record_lock, write_record::write_record, RegisterOptions, RegisteredProject,
};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

/// Registers `root` (by its canonical path) or updates its record by `opts` (`merge_record`), as one
/// read-modify-write under the record lock, and returns the record written. Idempotent, and never clears a bit. A
/// record that does not parse, or names another root, is replaced by a new one (the fork keeps the latter, setting its
/// root; here it is read through `parse_record`, as `registered_project_of` reads it). The registry decides whether
/// teardown may delete an index, so a failure to write is returned, never swallowed.
pub fn register_project(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
) -> io::Result<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let existing = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| parse_record(&text, &canonical));
        let rec = merge_record(existing, &canonical, opts, &now_iso());
        write_record(&file, &rec)?;
        Ok(rec)
    })
}
