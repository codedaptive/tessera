//! `V3` against the fork: SHA-256 of the SQL strings its migration 3 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v3::V3;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v3_is_the_forks_migration_3() {
    assert_eq!(V3.version, 3);
    assert_eq!(
        sql_hash(&V3),
        "909c151d512e1ffdee10bcc0a86f708139cfc0b0be97d7bb6c7fcfb4b5fd04ab"
    );
    assert_eq!(
        description_hash(&V3),
        "dd4c898ba22271588b533f4db3540f1aeff48aa883c90df5ed0c4748f534cb2a"
    );
}
