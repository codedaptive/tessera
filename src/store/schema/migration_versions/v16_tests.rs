//! `V16` against the fork: SHA-256 of the SQL strings its migration 16 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v16::V16;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v16_is_the_forks_migration_16() {
    assert_eq!(V16.version, 16);
    assert_eq!(
        sql_hash(&V16),
        "9635bb2b8be08875df369d0dca33d322386f9780fee5342e056aa3ae7605bc4d"
    );
    assert_eq!(
        description_hash(&V16),
        "7536ebcb564c51ce9995b9057aa9ae794d3356dab7653c730e76baadf3f63f01"
    );
}
