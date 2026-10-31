//! `V13`: migration 13, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep, TailRewrite};

/// Migration 13; `description` says what it does.
pub(in crate::store::schema) const V13: Migration = Migration {
    version: 13,
    description: "Retry a failed path reference when sync adds the file it names: file-name tails",
    steps: &[MigrationStep::RewriteTails(TailRewrite {
        update_sql: r#"UPDATE unresolved_refs SET name_tail = ? WHERE id = ?"#,
        select_sql: r#"SELECT id, reference_name, name_tail FROM unresolved_refs WHERE status = 'failed' AND reference_kind = 'references' AND reference_name LIKE '%/%.%'"#,
        reference_kind: Some("references"),
        only_when_changed: true,
    })],
};
