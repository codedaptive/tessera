//! `V4`: migration 4, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 4; `description` says what it does.
pub(in crate::store::schema) const V4: Migration = Migration {
    version: 4,
    description: "Drop redundant idx_edges_source / idx_edges_target (covered by source_kind / target_kind composites)",
    steps: &[
        MigrationStep::Sql(r#"
        DROP INDEX IF EXISTS idx_edges_source;
        DROP INDEX IF EXISTS idx_edges_target;
      "#),
    ],
};
