//! `IndexPhase::label`: the fork's progress phase strings (4fdda779, `src/extraction/index.ts:83`).

use super::IndexPhase;

impl IndexPhase {
    /// Return this phase's progress label.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Scanning => "scanning",
            Self::Parsing => "parsing",
            Self::Storing => "storing",
            Self::Resolving => "resolving",
            Self::Linking => "linking",
        }
    }
}
