//! `staging_name`: the file name a seed stages its copy under.

use store::location::DATABASE_FILENAME;

/// `tessera.db.seed-<pid>-<tag>.tmp` (the fork's `codegraph.db.seed-<pid>-<hex>.tmp`, seed.ts:684): the seeding
/// process's id, so a later seed can tell a dead seeder's copy from a live one's, and a random hex `tag` (4 random
/// bytes), so two seeds in one process share a name only by chance.
pub fn staging_name(pid: u32, tag: &str) -> String {
    format!("{DATABASE_FILENAME}.seed-{pid}-{tag}.tmp")
}
