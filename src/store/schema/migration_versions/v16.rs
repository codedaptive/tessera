//! `V16`: migration 16, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 16; `description` says what it does.
pub(in crate::store::schema) const V16: Migration = Migration {
    version: 16,
    description: "Retry a failed member reference through an import binding by its member: module-tail member index",
    steps: &[
        MigrationStep::Sql(r#"
        CREATE INDEX IF NOT EXISTS idx_unresolved_failed_module_member ON unresolved_refs(status, substr(reference_name, length(rtrim(reference_name, replace(reference_name, '.', ''))) + 1)) WHERE status = 'failed' AND name_tail GLOB 'module:*';
      "#),
    ],
};
