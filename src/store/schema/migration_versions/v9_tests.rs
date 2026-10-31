//! `V9` against the fork: SHA-256 of the SQL strings its migration 9 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v9::V9;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v9_is_the_forks_migration_9() {
    assert_eq!(V9.version, 9);
    assert_eq!(
        sql_hash(&V9),
        "3dc2dfc8c26adc10ac266aa37315fbbdd07a12a22be4604d5cd0cc094c91b1f9"
    );
    assert_eq!(
        description_hash(&V9),
        "c6874eeeab20abf5a9b085911918694e43f8d315ec590d4e32af3f856c549140"
    );
}
