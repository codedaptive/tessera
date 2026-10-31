//! `SchemaVersionsSql`: the statements that read and write the `schema_versions` table.

/// The fork's version bookkeeping, as SQL text a store runs (`src/db/migrations.ts` and `src/db/index.ts`). The
/// recorded version lives in the `schema_versions` table, not in `PRAGMA user_version`, which the fork never sets.
pub struct SchemaVersionsSql;

impl SchemaVersionsSql {
    /// The recorded version. The fork reads a NULL result (an empty table), or an error from a missing table, as 0.
    pub const CURRENT_VERSION: &'static str = "SELECT MAX(version) as version FROM schema_versions";

    /// Records one applied migration: its version, the time in milliseconds since the epoch, and its description.
    /// Runs in the same transaction as the migration's steps.
    pub const RECORD_MIGRATION: &'static str =
        "INSERT INTO schema_versions (version, applied_at, description) VALUES (?, ?, ?)";

    /// Records `SCHEMA_VERSION` on a new database right after `SCHEMA_SQL` ran, with `INITIAL_DESCRIPTION`, when the
    /// recorded version is below it. `SCHEMA_SQL` itself inserts only the version 1 row.
    pub const RECORD_INITIAL: &'static str =
        "INSERT OR IGNORE INTO schema_versions (version, applied_at, description) VALUES (?, ?, ?)";

    /// The description `RECORD_INITIAL` writes.
    pub const INITIAL_DESCRIPTION: &'static str = "Initial schema includes all migrations";
}
