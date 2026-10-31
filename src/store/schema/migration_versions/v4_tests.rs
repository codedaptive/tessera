//! `V4` against the fork: SHA-256 of the SQL strings its migration 4 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v4::V4;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v4_is_the_forks_migration_4() {
    assert_eq!(V4.version, 4);
    assert_eq!(
        sql_hash(&V4),
        "acbbde0c3fb8d82ca8b72cfb4375896b56426d281673d1a292d8988499a3c3a9"
    );
    assert_eq!(
        description_hash(&V4),
        "b650b99cea642044c7ae9f24513ed6ca363f4c4e3ab3e83b6012212aa4068807"
    );
}
