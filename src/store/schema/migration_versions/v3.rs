//! `V3`: migration 3, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 3; `description` says what it does.
pub(in crate::store::schema) const V3: Migration = Migration {
    version: 3,
    description: "Add lower(name) expression index for memory-efficient case-insensitive lookups",
    steps: &[MigrationStep::Sql(
        r#"
        CREATE INDEX IF NOT EXISTS idx_nodes_lower_name ON nodes(lower(name));
      "#,
    )],
};
