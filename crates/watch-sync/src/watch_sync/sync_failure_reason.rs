//! `sync_failure_reason`: the driver's degrade text for syncs that kept failing.

use crate::shared::PROGRAM_NAME;

/// `failures` syncs in a row failed, the last with `error`. Word for word the fork's (`flush`), except that the
/// command it names is `PROGRAM_NAME`'s.
pub(super) fn sync_failure_reason(failures: u32, error: &str) -> String {
    format!(
        "CodeGraph auto-sync failed {failures} times in a row; auto-sync disabled. Run `{PROGRAM_NAME} sync` (or \
         install git sync hooks) to refresh the graph after changes. Last error: {error}"
    )
}
