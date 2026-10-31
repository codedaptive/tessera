//! `V8` against the fork: SHA-256 of the SQL strings its migration 8 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v8::V8;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v8_is_the_forks_migration_8() {
    assert_eq!(V8.version, 8);
    assert_eq!(
        sql_hash(&V8),
        "afc664aeef08e1eb9d66e41530f756f56ab14f93180101c6cc5f6a568b566d25"
    );
    assert_eq!(
        description_hash(&V8),
        "51cba6a32977d4ec2a6057e98a16a480186cf9e7b20eb625f2d542141f3374ee"
    );
}
