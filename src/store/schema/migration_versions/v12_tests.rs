//! `V12` against the fork: SHA-256 of the SQL strings its migration 12 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v12::V12;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v12_is_the_forks_migration_12() {
    assert_eq!(V12.version, 12);
    assert_eq!(
        sql_hash(&V12),
        "736899c893adf9177eefb51a9ea3f60c5c35be5edbc299eb7686ee769b857f23"
    );
    assert_eq!(
        description_hash(&V12),
        "1d41a7ab076ef387fd1bc30910d44222dc1791b34a4bcf295f99bd8855ea7971"
    );
}
