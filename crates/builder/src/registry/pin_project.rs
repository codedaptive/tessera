//! Pinning a root (fork 4fdda779 project-registry.ts:307-323).

use super::{
    merge_record, now_iso::now_iso, parse_record, record_lock_wait::LOCK_WAIT, record_path,
    with_record_lock, write_record::write_record, RegisterOptions, RegisteredProject,
    PROJECT_FLAG_PINNED,
};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

/// Sets `PROJECT_FLAG_PINNED` on `root`'s record (by its canonical path), registering the root when it has no
/// record, as one read-modify-write under the record lock, and returns the record. Every other bit and field is kept.
/// A record already pinned is not rewritten. A record that does not parse, or names another root, reads as absent
/// (`parse_record`), as `register_project` documents, so it is replaced by a new pinned record.
pub fn pin_project(state_dir: &Path, root: &Path) -> io::Result<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let existing = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| parse_record(&text, &canonical));
        let pinned = existing.as_ref().is_some_and(|e| e.flags & PROJECT_FLAG_PINNED != 0);
        let mut rec = merge_record(existing, &canonical, &RegisterOptions::default(), &now_iso());
        if !pinned {
            rec.flags |= PROJECT_FLAG_PINNED;
            write_record(&file, &rec)?;
        }
        Ok(rec)
    })
}
