//! `remove_base_files`: delete the base tier files a sidecar no longer uses.

use std::path::Path;

use super::base_prefix::BASE_PREFIX;

/// Delete every base tier file beside `sidecar` (each generation's `.db`, its `-wal` and `-shm`, and an unfinished
/// build) except those of generation `keep`; `None` deletes them all. Best-effort: a file that cannot be deleted is
/// left for the next rebuild or discard, and a missing folder deletes nothing.
///
/// A reader may still hold an older base open. POSIX keeps an unlinked file readable through the descriptors open on
/// it, and a base file is never written after its rebuild, so the reader finishes on the whole old file and opens
/// the current one at its next generation check.
pub(super) fn remove_base_files(sidecar: &Path, keep: Option<i64>) {
    let Some(dir) = sidecar.parent() else {
        return;
    };
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let keep = keep.map(|generation| generation.to_string());
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(rest) = name.to_str().and_then(|n| n.strip_prefix(BASE_PREFIX)) else {
            continue;
        };
        let generation = rest.split('.').next().unwrap_or("");
        if keep.as_deref() != Some(generation) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
