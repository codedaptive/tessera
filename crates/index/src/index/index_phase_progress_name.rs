//! `IndexPhase::progress_name`: the phase's name in verbose progress.

use super::index_phase::IndexPhase;

impl IndexPhase {
    /// The fork's phase string for this phase (its `IndexProgress.phase`, fork 4fdda779), as verbose progress
    /// prints it: `scanning`, `parsing`, `storing`, `resolving` or `linking`.
    pub fn progress_name(self) -> &'static str {
        match self {
            IndexPhase::Scanning => "scanning",
            IndexPhase::Parsing => "parsing",
            IndexPhase::Storing => "storing",
            IndexPhase::Resolving => "resolving",
            IndexPhase::Linking => "linking",
        }
    }
}
