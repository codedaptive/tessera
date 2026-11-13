//! `wal_verdict`: whether a copy taken between two WAL sizes is a clean snapshot.

use super::SeedError;

/// Ok when the source's WAL was absent or empty both before and after the copy, so every committed page was in
/// the main file being copied and no writer appended meanwhile (S-119 Q3; it stands in for the fork's read
/// transaction held across the copy, seed.ts:518-521). Otherwise `SourceBusy` naming both sizes, an absent WAL
/// as 0.
pub fn wal_verdict(before: Option<u64>, after: Option<u64>) -> Result<(), SeedError> {
    let (before, after) = (before.unwrap_or(0), after.unwrap_or(0));
    if before == 0 && after == 0 {
        return Ok(());
    }
    Err(SeedError::SourceBusy(format!(
        "the source WAL held {before} bytes before the copy and {after} after"
    )))
}
