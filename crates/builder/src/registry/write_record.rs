//! Writing one record's file (fork 4fdda779 project-registry.ts:119-131).

use super::RegisteredProject;
use host_lock::lockfile::write_exclusive_temp;
use std::io;
use std::path::Path;

/// Writes `rec` to `file` atomically, so a reader never sees it half-written: pretty-printed JSON (two spaces) and
/// a trailing newline, as the fork, into a fresh 0600 temp file beside it (named by `write_exclusive_temp`, not as the
/// fork names it), renamed over the record. The temp file is removed when the rename fails.
pub(super) fn write_record(file: &Path, rec: &RegisteredProject) -> io::Result<()> {
    let text = serde_json::to_string_pretty(rec)? + "\n";
    let tmp = write_exclusive_temp(file, &text)?;
    std::fs::rename(&tmp, file).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}
