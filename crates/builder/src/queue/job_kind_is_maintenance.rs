//! `JobKind::is_maintenance`: the lowest-priority builder class.

use super::JobKind;

impl JobKind {
    /// True for the five maintenance-window steps, which wait behind SYNC and COLD work (SPEC item 16).
    pub fn is_maintenance(self) -> bool {
        matches!(
            self,
            JobKind::MaintainCleanUp
                | JobKind::MaintainTruncateWal
                | JobKind::MaintainRemoveGone
                | JobKind::MaintainPins
                | JobKind::MaintainKitRelease
        )
    }
}
