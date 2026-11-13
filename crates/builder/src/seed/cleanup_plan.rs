//! `cleanup_plan`: what a failed seed may remove of what it wrote.

use super::SeedCleanup;

/// The fork's `removeOwnFiles` (seed.ts:694-702). Nothing goes once a database is at the path (`database_present`):
/// another process installed one, and it relies on both files. The WAL goes while it is still the seed's own
/// (`wal_own`). The `.gitignore` goes while it is still the seed's own and the seed holds the target's writer lock
/// (`holds_target_lock`): a process holding that lock may be installing an index that relies on it.
pub fn cleanup_plan(
    database_present: bool,
    holds_target_lock: bool,
    wal_own: bool,
    gitignore_own: bool,
) -> SeedCleanup {
    SeedCleanup {
        remove_wal: !database_present && wal_own,
        remove_gitignore: !database_present && holds_target_lock && gitignore_own,
    }
}
