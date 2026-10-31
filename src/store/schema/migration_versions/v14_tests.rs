//! `V14` against the fork: SHA-256 of the SQL strings its migration 14 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v14::V14;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v14_is_the_forks_migration_14() {
    assert_eq!(V14.version, 14);
    assert_eq!(
        sql_hash(&V14),
        "59f6d83cacee8ff6634d2c501d182f3f3f8b1fd0ff2bddea7c8b56f1b83bf7c1"
    );
    assert_eq!(
        description_hash(&V14),
        "8435b82bf41d8c4a3da00799e51b833bd43f3fd55dbc8d4e89585014f718fb28"
    );
}
