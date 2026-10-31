//! `Migration`: every migration has its own version, a description to record and at least one step.

use std::collections::HashSet;

use super::MIGRATIONS;

#[test]
fn every_migration_is_complete_and_has_its_own_version() {
    let mut seen = HashSet::new();
    for migration in MIGRATIONS {
        assert!(
            seen.insert(migration.version),
            "v{} twice",
            migration.version
        );
        assert!(!migration.description.is_empty(), "v{}", migration.version);
        assert!(!migration.steps.is_empty(), "v{}", migration.version);
    }
}
