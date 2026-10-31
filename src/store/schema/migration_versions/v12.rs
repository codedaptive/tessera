//! `V12`: migration 12, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep, TailRewrite};

/// Migration 12; `description` says what it does.
pub(in crate::store::schema) const V12: Migration = Migration {
    version: 12,
    description: "Retry a failed import when sync adds the file it names: path tails and failed-import indexes",
    steps: &[
        MigrationStep::Sql(r#"
        CREATE INDEX IF NOT EXISTS idx_unresolved_failed_import_tail ON unresolved_refs(reference_kind, name_tail) WHERE status = 'failed' AND reference_kind = 'imports';
        CREATE INDEX IF NOT EXISTS idx_unresolved_failed_import_name ON unresolved_refs(reference_kind, reference_name) WHERE status = 'failed' AND reference_kind = 'imports';
      "#),
        MigrationStep::RewriteTails(TailRewrite {
            update_sql: r#"UPDATE unresolved_refs SET name_tail = ? WHERE id = ?"#,
            select_sql: r#"SELECT id, reference_name FROM unresolved_refs WHERE status = 'failed' AND reference_kind = 'imports' AND reference_name LIKE '%/%'"#,
            reference_kind: Some("imports"),
            only_when_changed: false,
        }),
    ],
};
