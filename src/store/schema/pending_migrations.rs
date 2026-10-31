//! `pending_migrations`: which migrations run on a database at a given recorded version.

use super::migration::Migration;
use super::migrations::MIGRATIONS;

/// The migrations a database at `recorded_version` needs: every migration whose version is above it, in ascending
/// order. This is the fork's `runMigrations` rule, which has no upper bound. A database at `SCHEMA_VERSION` or
/// above (written by a newer CodeGraph) gets none.
///
/// `recorded_version` is `SELECT MAX(version) FROM schema_versions` (see `SchemaVersionsSql`). It is 0 when that
/// table is missing or empty, as the fork's `getCurrentVersion` reads it, so such a database gets every migration
/// from 2 on.
///
/// Which databases are migrated at all is the opener's rule, as in the fork. A new database runs `SCHEMA_SQL` and
/// records `SCHEMA_VERSION` with no migrations. A writer opening an existing database migrates it when its
/// recorded version is below `SCHEMA_VERSION`. A read-only opener never migrates.
pub fn pending_migrations(recorded_version: u32) -> Vec<&'static Migration> {
    MIGRATIONS
        .iter()
        .filter(|migration| migration.version > recorded_version)
        .collect()
}
