//! `SCHEMA_VERSION`: the schema version `SCHEMA_SQL` and the migrations bring a database to.

/// The current schema version (the fork's `CURRENT_SCHEMA_VERSION`). It equals the highest migration's version.
pub const SCHEMA_VERSION: u32 = 16;
