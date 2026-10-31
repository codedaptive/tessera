//! `SCHEMA_SQL`: the CodeGraph schema, as the fork's `src/db/schema.sql` writes it.

/// The whole schema text: `schema.sql` beside this file, a byte-for-byte copy of the fork's `src/db/schema.sql` at
/// the pinned reference commit. A new database runs it, then records `SCHEMA_VERSION`, as the fork's
/// `DatabaseConnection.initialize` does. Every `CREATE` in it is `IF NOT EXISTS`. The `INSERT` of the version 1 row
/// near its top is not, so the whole text runs once, on a new database.
pub const SCHEMA_SQL: &str = include_str!("schema.sql");
