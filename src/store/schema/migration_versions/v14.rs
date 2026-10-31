//! `V14`: migration 14, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep, TailRewrite};

/// Migration 14; `description` says what it does.
pub(in crate::store::schema) const V14: Migration = Migration {
    version: 14,
    description:
        "Retry a failed route module reference when sync adds or changes its file: module tails",
    steps: &[MigrationStep::RewriteTails(TailRewrite {
        update_sql: r#"UPDATE unresolved_refs SET name_tail = ? WHERE id = ?"#,
        select_sql: r#"SELECT id, reference_name, reference_kind, name_tail FROM unresolved_refs
          WHERE (reference_name GLOB 'lazy-import:*' OR reference_name GLOB 'import:*' OR reference_name GLOB 'layout:*')
            AND +status = 'failed' AND +reference_kind IN ('references', 'calls')"#,
        reference_kind: None,
        only_when_changed: true,
    })],
};
