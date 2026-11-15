//! What removing a record file reports (fork 4fdda779 project-registry.ts:342-351).

use std::io;

/// What removing a record file reports: true when it was removed, false when there was none (`NotFound`); any other
/// error is returned as it is.
pub(super) fn removal_outcome(removal: io::Result<()>) -> io::Result<bool> {
    match removal {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
