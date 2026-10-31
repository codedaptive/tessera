//! `pending_migrations`: the fork's rule, as its db-perf, generated-flag-index, migrations-synthesis-json and
//! sync-*-retry tests replay it.

use super::{pending_migrations, SCHEMA_VERSION};

fn versions(recorded: u32) -> Vec<u32> {
    pending_migrations(recorded)
        .iter()
        .map(|m| m.version)
        .collect()
}

#[test]
fn a_database_with_no_recorded_version_gets_every_migration() {
    // No schema_versions table, or an empty one, reads as version 0 (pr19-improvements deletes every row).
    assert_eq!(versions(0), (2..=SCHEMA_VERSION).collect::<Vec<_>>());
    assert_eq!(versions(1), (2..=SCHEMA_VERSION).collect::<Vec<_>>());
}

#[test]
fn a_database_gets_every_migration_above_its_version_in_order() {
    assert_eq!(versions(5), (6..=SCHEMA_VERSION).collect::<Vec<_>>());
    assert_eq!(versions(8), (9..=SCHEMA_VERSION).collect::<Vec<_>>());
    assert_eq!(versions(9), (10..=SCHEMA_VERSION).collect::<Vec<_>>());
    assert_eq!(versions(15), vec![16]);
}

#[test]
fn a_current_or_newer_database_gets_none() {
    assert!(versions(SCHEMA_VERSION).is_empty());
    assert!(versions(SCHEMA_VERSION + 4).is_empty());
}
