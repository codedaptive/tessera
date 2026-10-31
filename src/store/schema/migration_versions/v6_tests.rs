//! `V6` against the fork: SHA-256 of the SQL strings its migration 6 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v6::V6;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v6_is_the_forks_migration_6() {
    assert_eq!(V6.version, 6);
    assert_eq!(
        sql_hash(&V6),
        "3cfee9a3d447b97010d40ac3dc23e96cec554808e22b0cf0083e31bf13fef5f5"
    );
    assert_eq!(
        description_hash(&V6),
        "d21125d43c5955a9576bbfa89092050592f27c5ee2b98450b1690605603021ea"
    );
}
