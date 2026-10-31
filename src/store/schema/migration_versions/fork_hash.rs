//! Test support: the hashes the `v*_tests.rs` files compare against the fork's source.

use sha2::{Digest, Sha256};

use crate::store::schema::{Migration, MigrationStep};

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A step's SQL strings in the order the fork's source spells them (a tail rewrite prepares its UPDATE first).
fn texts(step: &MigrationStep) -> Vec<&'static str> {
    match step {
        MigrationStep::Sql(sql) => vec![*sql],
        MigrationStep::AddColumnIfMissing { sql, .. } => vec![*sql],
        MigrationStep::RewriteTails(rewrite) => vec![rewrite.update_sql, rewrite.select_sql],
    }
}

/// SHA-256 (hex) of the migration's SQL strings in step order, joined with NUL.
pub(super) fn sql_hash(migration: &Migration) -> String {
    let joined = migration
        .steps
        .iter()
        .flat_map(texts)
        .collect::<Vec<_>>()
        .join("\0");
    sha256_hex(&joined)
}

/// SHA-256 (hex) of the migration's description.
pub(super) fn description_hash(migration: &Migration) -> String {
    sha256_hex(migration.description)
}
