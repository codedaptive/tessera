//! `V11` against the fork: SHA-256 of the SQL strings its migration 11 passes to `db.exec` and `db.prepare`, in
//! source order and joined with NUL (its `PRAGMA table_info` probes left out), and of its description, taken from
//! `src/db/migrations.ts` at the pinned commit f2b04c92.

use super::v11::V11;
use crate::store::schema::migration_versions::fork_hash::{description_hash, sql_hash};

#[test]
fn v11_is_the_forks_migration_11() {
    assert_eq!(V11.version, 11);
    assert_eq!(
        sql_hash(&V11),
        "5ad261410e684df2c7aea237352ab761734bc69efc9999f83faa8ca717f15181"
    );
    assert_eq!(
        description_hash(&V11),
        "7c536298669252b9034359fc0fe3d3a73bfcae9a5c6d326bced7bbcbf3987b9a"
    );
}
