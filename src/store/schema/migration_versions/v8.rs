//! `V8`: migration 8, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 8; `description` says what it does.
pub(in crate::store::schema) const V8: Migration = Migration {
    version: 8,
    description: "Track attempted-but-unresolvable refs as status=failed so sync can retry them when a changed file adds a matching symbol (#1240)",
    steps: &[
        MigrationStep::AddColumnIfMissing {
            table: "unresolved_refs",
            column: "status",
            sql: r#"ALTER TABLE unresolved_refs ADD COLUMN status TEXT NOT NULL DEFAULT 'pending'"#,
        },
        MigrationStep::AddColumnIfMissing {
            table: "unresolved_refs",
            column: "name_tail",
            sql: r#"ALTER TABLE unresolved_refs ADD COLUMN name_tail TEXT NOT NULL DEFAULT ''"#,
        },
        MigrationStep::Sql(r#"
        CREATE INDEX IF NOT EXISTS idx_unresolved_status ON unresolved_refs(status);
        CREATE INDEX IF NOT EXISTS idx_unresolved_failed_tail ON unresolved_refs(name_tail) WHERE status = 'failed';
      "#),
    ],
};
