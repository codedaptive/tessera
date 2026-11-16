//! A record with the pinned bit set, and whether to write it (fork 4fdda779 project-registry.ts:307-323).

use super::{merge_record, RegisterOptions, RegisteredProject, PROJECT_FLAG_PINNED};

/// `existing` (or, when None, a new record for `canonical_root` registered at `now_iso`; `merge_record` with no
/// options) with the pinned bit set, and whether it must be written: false only when `existing` was already pinned,
/// which leaves it as it was.
pub(super) fn pinned_record(
    existing: Option<RegisteredProject>,
    canonical_root: &str,
    now_iso: &str,
) -> (RegisteredProject, bool) {
    let mut rec = merge_record(existing, canonical_root, &RegisterOptions::default(), now_iso);
    if rec.flags & PROJECT_FLAG_PINNED != 0 {
        return (rec, false);
    }
    rec.flags |= PROJECT_FLAG_PINNED;
    (rec, true)
}
