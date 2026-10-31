//! `Migration`: one schema version step (CodeGraph's `Migration` in `src/db/migrations.ts`).

use super::migration_step::MigrationStep;

/// One migration: the version it brings a database to, the description recorded in `schema_versions` when it is
/// applied, and its steps in the order they run. A store runs the steps and records the version in one
/// transaction per migration, as the fork's `runMigrations` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Migration {
    /// The schema version this migration brings the database to.
    pub version: u32,
    /// The text recorded in `schema_versions.description`.
    pub description: &'static str,
    /// What to run, in order.
    pub steps: &'static [MigrationStep],
}
