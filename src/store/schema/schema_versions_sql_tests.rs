//! `SchemaVersionsSql`: the fork's bookkeeping statements, verbatim.

use super::{SchemaVersionsSql, SCHEMA_SQL};

#[test]
fn the_statements_are_the_forks() {
    assert_eq!(
        SchemaVersionsSql::CURRENT_VERSION,
        "SELECT MAX(version) as version FROM schema_versions"
    );
    assert_eq!(
        SchemaVersionsSql::RECORD_MIGRATION,
        "INSERT INTO schema_versions (version, applied_at, description) VALUES (?, ?, ?)"
    );
    assert_eq!(
        SchemaVersionsSql::RECORD_INITIAL,
        "INSERT OR IGNORE INTO schema_versions (version, applied_at, description) VALUES (?, ?, ?)"
    );
    assert_eq!(
        SchemaVersionsSql::INITIAL_DESCRIPTION,
        "Initial schema includes all migrations"
    );
}

#[test]
fn the_table_they_use_is_the_one_the_schema_creates() {
    assert!(SCHEMA_SQL.contains(
        "CREATE TABLE IF NOT EXISTS schema_versions (\n    version INTEGER PRIMARY KEY,\n    applied_at INTEGER NOT \
         NULL,\n    description TEXT\n);"
    ));
}
