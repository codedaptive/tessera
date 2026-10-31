//! `V7`: migration 7, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 7; `description` says what it does.
pub(in crate::store::schema) const V7: Migration = Migration {
    version: 7,
    description: "Add name_segment_vocab — prose-word → symbol-name lookup for the prompt hook’s graph-derived gate",
    steps: &[
        MigrationStep::Sql(r#"
        CREATE TABLE IF NOT EXISTS name_segment_vocab (
          segment TEXT NOT NULL,
          name TEXT NOT NULL,
          PRIMARY KEY (segment, name)
        ) WITHOUT ROWID;
      "#),
    ],
};
