//! `SCHEMA_SQL` is the fork's `src/db/schema.sql` byte for byte.

use sha2::{Digest, Sha256};

use super::SCHEMA_SQL;
use crate::store::reference_tail::{MEMBER_TAIL_SQL, MODULE_PARKED_SQL};

/// SHA-256 and length of `git show f2b04c92:src/db/schema.sql` in the fork (blob 944e5ffc).
const FORK_SCHEMA_SHA256: &str = "c204a9a927e65ac8d909a5af32f0e7ee8029c788f9a4dbe19796295a83a5dedb";
const FORK_SCHEMA_LEN: usize = 11_730;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_schema_text_is_the_forks_bytes() {
    assert_eq!(SCHEMA_SQL.len(), FORK_SCHEMA_LEN);
    assert_eq!(
        hex(&Sha256::digest(SCHEMA_SQL.as_bytes())),
        FORK_SCHEMA_SHA256
    );
}

#[test]
fn the_schema_text_starts_with_its_header_and_records_version_one() {
    assert!(SCHEMA_SQL.starts_with("-- CodeGraph SQLite Schema\n-- Version 1\n"));
    assert!(SCHEMA_SQL.contains("VALUES (1, strftime('%s', 'now') * 1000, 'Initial schema');"));
}

#[test]
fn the_member_index_is_spelled_with_the_expression_the_queries_use() {
    // The fork's sync-import-member-retry test: SQLite uses the expression index only for this exact spelling.
    let start = SCHEMA_SQL
        .find("CREATE INDEX IF NOT EXISTS idx_unresolved_failed_module_member")
        .expect("the member index is defined");
    let end = start + SCHEMA_SQL[start..].find(';').expect("the definition ends") + 1;
    assert_eq!(
        &SCHEMA_SQL[start..end],
        format!(
            "CREATE INDEX IF NOT EXISTS idx_unresolved_failed_module_member ON unresolved_refs(status, \
             {MEMBER_TAIL_SQL}) WHERE {MODULE_PARKED_SQL};"
        )
    );
}

#[test]
fn the_fts_section_the_fork_splits_out_is_present() {
    // The fork's initialize runs the FTS5 section on its own (from this marker to the end of the nodes_au trigger)
    // so a SQLite without FTS5 still gets every other table and index.
    let marker = SCHEMA_SQL
        .find("-- Full-text search index on node names, docstrings, and signatures")
        .expect("the FTS marker is present");
    let trigger = SCHEMA_SQL
        .find("CREATE TRIGGER IF NOT EXISTS nodes_au")
        .expect("the update trigger is present");
    assert!(marker < trigger);
    assert!(
        SCHEMA_SQL[marker..].contains("CREATE VIRTUAL TABLE IF NOT EXISTS nodes_fts USING fts5(")
    );
}
