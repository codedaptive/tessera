//! `V13` against the fork: SHA-256 of the SQL strings its migration 13 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v13::V13;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v13_is_the_forks_migration_13() {
    assert_eq!(V13.version, 13);
    assert_eq!(
        sql_hash(&V13),
        "4a36870c37285b820602ed62bb2087f9bee6c437dc6bcf0d192ba40fdd9bb7bd"
    );
    assert_eq!(
        description_hash(&V13),
        "605c43d09cbe6e407d974ab7acda416876a9dc4a105c990961770043e8b885db"
    );
}
