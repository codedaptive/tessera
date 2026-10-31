//! `V15` against the fork: SHA-256 of the SQL strings its migration 15 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v15::V15;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v15_is_the_forks_migration_15() {
    assert_eq!(V15.version, 15);
    assert_eq!(
        sql_hash(&V15),
        "1a54405936e2def73407c35e34fd1de3d06a02666bc894f6cfbc5dd4cacc763c"
    );
    assert_eq!(
        description_hash(&V15),
        "afa89e10889d0109ab3f87bce6cc817ff8be612d054f4b4b486b8acb1de48ff7"
    );
}
