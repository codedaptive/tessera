//! Done 6 (a), second half: the overlay holds the changed paths only, and is smaller than the base.
use std::collections::BTreeSet;

use crate::done::Assertion;

/// Assertion "6a2": PASS when the overlay db's files table holds exactly the added and modified paths of `changed`
/// (`(kind, path)`, kind `A`, `M` or `D`), its path tombstones exactly the deleted ones, and the overlay db's bytes
/// (page count times page size) are fewer than the base db's.
///
/// The bound: an overlay holds rows only for the changed paths (server spec rule 11), so a copy of the base would be
/// at least the base's size, and an overlay over a base of many files with a few changed stays below it. The store
/// also copies the base's reference rows for each key the changed files touch (store copy_base_key_groups.rs:21-40);
/// that is by design, and those rows sit inside the same byte bound, so the check bounds bytes rather than counting
/// rows.
pub fn judge_overlay_bound(
    changed: &[(char, String)],
    files: &[String],
    tombstones: &[String],
    base_bytes: u64,
    overlay_bytes: u64,
) -> Assertion {
    let paths_of = |kinds: &[char]| -> BTreeSet<&str> {
        changed.iter().filter(|(kind, _)| kinds.contains(kind)).map(|(_, path)| path.as_str()).collect()
    };
    let (written, deleted) = (paths_of(&['A', 'M']), paths_of(&['D']));
    let files: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let tombstones: BTreeSet<&str> = tombstones.iter().map(String::as_str).collect();
    Assertion {
        id: "6a2".into(),
        pass: files == written && tombstones == deleted && overlay_bytes < base_bytes,
        evidence: format!(
            "files {files:?} for added/modified {written:?}; tombstones {tombstones:?} for deleted {deleted:?}; \
             overlay {overlay_bytes} bytes, base {base_bytes} bytes"
        ),
        owner: "sync".into(),
        site: "crates/index/src/overlay/build_overlay.rs:31".into(),
    }
}
