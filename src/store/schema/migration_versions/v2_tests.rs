//! `V2` against the fork: SHA-256 of the SQL strings its migration 2 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v2::V2;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v2_is_the_forks_migration_2() {
    assert_eq!(V2.version, 2);
    assert_eq!(
        sql_hash(&V2),
        "2d6c8bdeee2fb784c4251e79841aa4d50b74e8e6aabe9aa5bfed64a1a298de31"
    );
    assert_eq!(
        description_hash(&V2),
        "369b3cad73dfd6b152bd3e98e6c21f6c6dfb996e280226bd1764858a6516f3ec"
    );
}
