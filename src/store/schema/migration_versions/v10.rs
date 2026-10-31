//! `V10`: migration 10, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 10; `description` says what it does.
pub(in crate::store::schema) const V10: Migration = Migration {
    version: 10,
    description:
        "Track synthesis inputs and stabilize synthesis traversal for incremental refresh (#1988)",
    steps: &[MigrationStep::Sql(
        r#"
        DROP INDEX IF EXISTS idx_nodes_kind;
        CREATE INDEX idx_nodes_kind ON nodes(kind, file_path, start_line, id);
        CREATE TABLE IF NOT EXISTS synthesis_inputs (
          file_path TEXT PRIMARY KEY REFERENCES files(path) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_edges_synthesis_site ON edges(CASE WHEN json_valid(metadata) THEN json_extract(metadata, '$.registeredAt') END)
          WHERE CASE WHEN json_valid(metadata) THEN json_extract(metadata, '$.synthesizedBy') END IS NOT NULL;
        UPDATE edges SET metadata = json_set(CASE WHEN json_valid(metadata) THEN metadata ELSE '{}' END, '$.synthesizedBy', 'go-method-contains')
          WHERE kind = 'contains' AND provenance IS NULL AND EXISTS (
            SELECT 1 FROM nodes s JOIN nodes t ON t.id = edges.target
            WHERE s.id = edges.source AND s.language = 'go' AND t.language = 'go'
              AND s.kind IN ('struct', 'class', 'interface', 'enum', 'type_alias') AND t.kind = 'method'
              AND s.file_path != t.file_path
          );
        INSERT OR REPLACE INTO project_metadata(key, value, updated_at)
          VALUES ('synthesis_pending', '1', 0);
      "#,
    )],
};
