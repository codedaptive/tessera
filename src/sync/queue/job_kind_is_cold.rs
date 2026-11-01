//! `JobKind::is_cold`: which class a kind is in.

use super::JobKind;

impl JobKind {
    /// True for the COLD class (the fork's `COLD_KINDS`: `cold-build` alone), which waits behind every waiting
    /// SYNC-class job (SPEC item 10).
    pub fn is_cold(self) -> bool {
        matches!(self, JobKind::ColdBuild)
    }
}
