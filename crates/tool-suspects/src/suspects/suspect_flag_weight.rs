//! `SuspectFlag::weight`: how much the flag adds to an edge's score.

use super::SuspectFlag;

impl SuspectFlag {
    /// The fork's `FLAG_WEIGHT`, std-collision highest. Weights add, so missing-import plus several-definitions (5)
    /// outranks std-collision alone (4).
    pub fn weight(self) -> u32 {
        match self {
            SuspectFlag::StdCollision => 4,
            SuspectFlag::MissingImport => 3,
            SuspectFlag::SeveralDefinitions => 2,
            SuspectFlag::LowConfidence => 1,
        }
    }
}
