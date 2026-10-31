//! `SCHEMA_VERSION`: the fork's `CURRENT_SCHEMA_VERSION`, which tracks the highest migration.

use super::{MIGRATIONS, SCHEMA_VERSION};

#[test]
fn the_version_is_the_forks_and_the_highest_migration() {
    assert_eq!(SCHEMA_VERSION, 16);
    assert_eq!(
        MIGRATIONS.iter().map(|m| m.version).max(),
        Some(SCHEMA_VERSION)
    );
}
