//! `V11`: migration 11, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 11; `description` says what it does.
pub(in crate::store::schema) const V11: Migration = Migration {
    version: 11,
    description: "Guard synthesis metadata lookups against malformed JSON",
    steps: &[MigrationStep::Sql(
        r#"
        DROP INDEX IF EXISTS idx_edges_synthesis_site;
        CREATE INDEX idx_edges_synthesis_site
          ON edges(CASE WHEN json_valid(metadata) THEN json_extract(metadata, '$.registeredAt') END)
          WHERE CASE WHEN json_valid(metadata) THEN json_extract(metadata, '$.synthesizedBy') END IS NOT NULL;
      "#,
    )],
};
