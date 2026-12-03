//! `Completeness::is_complete`.

use super::Completeness;

impl Completeness {
    /// True when no reason applies (SPEC-codegraph-server rule 45).
    pub fn is_complete(&self) -> bool {
        self.reasons.is_empty()
    }
}
