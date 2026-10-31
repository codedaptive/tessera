//! `V6`: migration 6, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 6; `description` says what it does.
pub(in crate::store::schema) const V6: Migration = Migration {
    version: 6,
    description: "Dedup duplicate edge rows and add a UNIQUE identity index so INSERT OR IGNORE actually dedups (#1034)",
    steps: &[
        MigrationStep::Sql(r#"
        DELETE FROM edges
        WHERE id NOT IN (
          SELECT MIN(id) FROM edges
          GROUP BY source, target, kind, IFNULL(line, -1), IFNULL(col, -1)
        );
        CREATE UNIQUE INDEX IF NOT EXISTS idx_edges_identity
          ON edges(source, target, kind, IFNULL(line, -1), IFNULL(col, -1));
      "#),
    ],
};
