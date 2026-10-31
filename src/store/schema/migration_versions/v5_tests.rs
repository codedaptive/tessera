//! `V5` against the fork: SHA-256 of the SQL strings its migration 5 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v5::V5;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v5_is_the_forks_migration_5() {
    assert_eq!(V5.version, 5);
    assert_eq!(
        sql_hash(&V5),
        "959302cc6866b1a169a91ec9e065be6ebc622cf0a091e75e16ad707a0086c3c6"
    );
    assert_eq!(
        description_hash(&V5),
        "7ad50c42ad1007cf182631a58bf9f15e0ea38751abb4fd8d4c5807253c550b75"
    );
}
