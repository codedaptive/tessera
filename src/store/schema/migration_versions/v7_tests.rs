//! `V7` against the fork: SHA-256 of the SQL strings its migration 7 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v7::V7;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v7_is_the_forks_migration_7() {
    assert_eq!(V7.version, 7);
    assert_eq!(
        sql_hash(&V7),
        "54b5a013a26612f48d2c5a05202873030434f62cc18791eac4738d2e65747cd7"
    );
    assert_eq!(
        description_hash(&V7),
        "51f503200c84818a3759a171c7c19818724a00e72729db525a2ce0599ab46c7c"
    );
}
