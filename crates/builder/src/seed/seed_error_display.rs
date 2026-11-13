//! `Display` for `SeedError`: one line a log or a job record can show.

use std::fmt;

use super::SeedError;

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeedError::NoSourceIndex(root) => write!(f, "{} has no index to seed from", root.display()),
            SeedError::TargetTaken(root) => write!(f, "{} already has an index", root.display()),
            SeedError::TargetLocked(root) => {
                write!(f, "{}'s index is locked by another process", root.display())
            }
            SeedError::SourceBusy(reason) => write!(f, "seed source busy: {reason}"),
            SeedError::Io(reason) => write!(f, "seed I/O failed: {reason}"),
            SeedError::Store(reason) => write!(f, "seed store call failed: {reason}"),
        }
    }
}

impl std::error::Error for SeedError {}
