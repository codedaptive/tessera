//! Registering a root (fork 4fdda779 project-registry.ts:119-131, :247-274).

use super::{
    merge_record, now_iso::now_iso, parse_record, record_path, with_record_lock, RegisterOptions,
    RegisteredProject,
};
use host_lock::lockfile::write_exclusive_temp;
use shared::git::canonical_path;
use std::io;
use std::path::Path;
use std::time::Duration;

/// How long a registration waits for the record lock: a live holder can be descheduled for seconds under load, and
/// teardown holds the lock across a git call bounded at 5 s and a recursive index deletion (fork :146-155).
const LOCK_WAIT: Duration = Duration::from_secs(30);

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

/// Writes `rec` to `file` atomically, so a reader never sees it half-written: pretty-printed JSON (two spaces) and
/// a trailing newline, as the fork, into a fresh 0600 temp file beside it (named by `write_exclusive_temp`, not as the
/// fork names it), renamed over the record. The temp file is removed when the rename fails.
fn write_record(file: &Path, rec: &RegisteredProject) -> io::Result<()> {
    let text = serde_json::to_string_pretty(rec)? + "\n";
    let tmp = write_exclusive_temp(file, &text)?;
    std::fs::rename(&tmp, file).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}
