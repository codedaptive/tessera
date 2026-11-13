//! `staging_name`: the file name a seed stages its copy under.

use store::location::DATABASE_FILENAME;

/// `tessera.db.seed-<pid>-<tag>.tmp` (the fork's `codegraph.db.seed-<pid>-<hex>.tmp`, seed.ts:685): the seeding
/// process's id, so a later seed can tell a dead seeder's copy from a live one's, and a random hex `tag`, so two
/// seeds in one process never share a name.
pub fn staging_name(pid: u32, tag: &str) -> String {
    format!("{DATABASE_FILENAME}.seed-{pid}-{tag}.tmp")
}
