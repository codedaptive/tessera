//! `V15`: migration 15, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 15; `description` says what it does.
pub(in crate::store::schema) const V15: Migration = Migration {
    version: 15,
    description: "Retry a failed reference through an import binding by its whole name: module-tail name index",
    steps: &[
        MigrationStep::Sql(r#"
        CREATE INDEX IF NOT EXISTS idx_unresolved_failed_module_name ON unresolved_refs(status, reference_name) WHERE status = 'failed' AND name_tail GLOB 'module:*';
      "#),
    ],
};
