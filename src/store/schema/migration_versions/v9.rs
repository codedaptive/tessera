//! `V9`: migration 9, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 9; `description` says what it does.
pub(in crate::store::schema) const V9: Migration = Migration {
    version: 9,
    description: "Add files.generated — index-time content-header generated-file detection for ranking (#1500)",
    steps: &[
        MigrationStep::AddColumnIfMissing {
            table: "files",
            column: "generated",
            sql: r#"ALTER TABLE files ADD COLUMN generated INTEGER NOT NULL DEFAULT 0"#,
        },
        MigrationStep::Sql(r#"CREATE INDEX IF NOT EXISTS idx_files_generated ON files(path) WHERE generated = 1"#),
    ],
};
