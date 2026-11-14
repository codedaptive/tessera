//! `SuspectFlag::as_str`: the flag's name in reports.

use super::SuspectFlag;

impl SuspectFlag {
    /// The fork's flag string, as the text and JSON reports print it.
    pub fn as_str(self) -> &'static str {
        match self {
            SuspectFlag::StdCollision => "std-collision",
            SuspectFlag::MissingImport => "missing-import",
            SuspectFlag::SeveralDefinitions => "several-definitions",
            SuspectFlag::LowConfidence => "low-confidence",
        }
    }
}
