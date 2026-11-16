//! A record with the pinned bit cleared, and whether to write it (fork 4fdda779 project-registry.ts:325-340).

use super::{RegisteredProject, PROJECT_FLAG_PINNED};

/// `rec` with the pinned bit cleared, and whether it must be written: false when it was not pinned, which leaves it
/// as it was.
pub(super) fn unpinned_record(mut rec: RegisteredProject) -> (RegisteredProject, bool) {
    if rec.flags & PROJECT_FLAG_PINNED == 0 {
        return (rec, false);
    }
    rec.flags &= !PROJECT_FLAG_PINNED;
    (rec, true)
}
