//! `V5`: migration 5, as the fork's `src/db/migrations.ts` defines it. The SQL text and the description are
//! byte-identical to the fork's.

use crate::store::schema::{Migration, MigrationStep};

/// Migration 5; `description` says what it does.
pub(in crate::store::schema) const V5: Migration = Migration {
    version: 5,
    description: "Add nodes.return_type — normalized return/result type for receiver-type inference (C++ singletons/factories, #645)",
    steps: &[
        MigrationStep::Sql(r#"
        ALTER TABLE nodes ADD COLUMN return_type TEXT;
      "#),
    ],
};
