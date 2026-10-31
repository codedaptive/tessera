//! `V10` against the fork: SHA-256 of the SQL strings its migration 10 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v10::V10;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v10_is_the_forks_migration_10() {
    assert_eq!(V10.version, 10);
    assert_eq!(
        sql_hash(&V10),
        "f629ab73bf93f0c755373d1a6a940239fd70b8c38ed41e10be5a0634bc74eec7"
    );
    assert_eq!(
        description_hash(&V10),
        "eb41931c669bf87c84c945f79c0c5b518d525ecf0c27f4d331c95d568a4dc9e0"
    );
}
