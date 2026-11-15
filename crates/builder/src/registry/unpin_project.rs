//! Unpinning a root (fork 4fdda779 project-registry.ts:325-340).

use super::{
    parse_record, record_lock_wait::LOCK_WAIT, record_path, with_record_lock,
    write_record::write_record, RegisteredProject, PROJECT_FLAG_PINNED,
};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

/// Clears `PROJECT_FLAG_PINNED` on `root`'s record (by its canonical path) under the record lock and returns the
/// record; every other bit and field is kept, and a record not pinned is not rewritten. None when the root has no
/// valid record. A record that does not parse, or names another root, reads as absent (`parse_record`), as
/// `register_project` documents, so it gives None and is left as it is.
pub fn unpin_project(state_dir: &Path, root: &Path) -> io::Result<Option<RegisteredProject>> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let Some(existing) = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| parse_record(&text, &canonical))
        else {
            return Ok(None);
        };
        let (rec, write) = unpinned_record(existing);
        if write {
            write_record(&file, &rec)?;
        }
        Ok(Some(rec))
    })
}

/// `rec` with the pinned bit cleared, and whether it must be written: false when it was not pinned, which leaves it
/// as it was.
pub(super) fn unpinned_record(mut rec: RegisteredProject) -> (RegisteredProject, bool) {
    if rec.flags & PROJECT_FLAG_PINNED == 0 {
        return (rec, false);
    }
    rec.flags &= !PROJECT_FLAG_PINNED;
    (rec, true)
}
