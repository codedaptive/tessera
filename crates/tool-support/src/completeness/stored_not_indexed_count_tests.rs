use std::collections::BTreeMap;

use ::shared::{ExtractionError, FileRecord, Language, Node, Severity, UnresolvedReference};
use ::store::{DominantFileResult, FileReads, StoreError, SyncReads};

use super::*;

/// The file records a test hands `stored_not_indexed_count`. The trait defaults for `failed_parse_count`,
/// `no_extractor_count`, and `fallback_only_count` apply store's per-file rules over `all_files`.
struct Files {
    records: Vec<FileRecord>,
    metadata: BTreeMap<String, String>,
    metadata_error: bool,
}

impl FileReads for Files {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        Ok(self.records.clone())
    }
    fn file_by_path(&self, _path: &str) -> Result<Option<FileRecord>, StoreError> {
        Ok(None)
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        Ok(Vec::new())
    }
    fn cobol_files_by_stem(&self, _member: &str) -> Result<Vec<Node>, StoreError> {
        Ok(Vec::new())
    }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        Ok(None)
    }
}

impl SyncReads for Files {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        if self.metadata_error {
            return Err(StoreError::ReadOnly);
        }
        Ok(self.metadata.get(key).cloned())
    }
    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> { Ok(Vec::new()) }
    fn pending_references_in_files_after(&self, _: &[String], _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, StoreError> { Ok(Vec::new()) }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, StoreError> { Ok(false) }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, StoreError> { Ok(false) }
}

/// A Rust file record with `node_count` nodes and one extraction error per `(severity, code)` in `errors`.
fn file(path: &str, node_count: u32, errors: &[(Severity, Option<&str>)]) -> FileRecord {
    let error = |(severity, code): &(Severity, Option<&str>)| ExtractionError {
        message: "parse failed".to_string(),
        file_path: None,
        line: None,
        column: None,
        severity: *severity,
        code: code.map(str::to_string),
    };
    FileRecord {
        path: path.to_string(),
        content_hash: "h".to_string(),
        language: Language::Rust,
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count,
        errors: Some(errors.iter().map(error).collect()),
        generated: Some(false),
    }
}

fn counts_failed_parse_no_extractor_and_fallback_only_files_once_each(case_name: &str) {
    use Severity::{Error, Warning};
    let rows = [
        ("nodes and an uncoded error", vec![file("a.rs", 3, &[(Error, None)])], 0),
        ("no nodes and no errors", vec![file("a.rs", 0, &[])], 1),
        ("nodes and a parse_error", vec![file("a.rs", 3, &[(Warning, Some("parse_error"))])], 1),
        ("a parser_error", vec![file("a.rs", 3, &[(Warning, Some("parser_error"))])], 1),
        (
            "a mix",
            vec![
                file("a.rs", 3, &[(Error, None)]),
                file("b.rs", 0, &[]),
                file("c.rs", 2, &[(Error, Some("parse_error"))]),
                file("d.rs", 1, &[(Error, Some("parser_error"))]),
                file("e.rs", 4, &[]),
            ],
            3,
        ),
        ("nodes and fallback only", vec![file("a.rs", 3, &[(Warning, Some("fallback_only"))])], 1),
        ("no nodes and fallback only", vec![file("a.rs", 0, &[(Warning, Some("fallback_only"))])], 1),
        (
            "fallback and parse error",
            vec![file("a.rs", 3, &[(Warning, Some("fallback_only")), (Warning, Some("parse_error"))])],
            1,
        ),
        (
            "fallback and no extractor",
            vec![file("a.rs", 0, &[(Warning, Some("fallback_only")), (Warning, Some("no_extractor"))])],
            1,
        ),
        (
            "failed parse, no extractor, fallback and clean",
            vec![
                file("a.rs", 1, &[(Warning, Some("parse_error"))]),
                file("b.rs", 0, &[(Warning, Some("no_extractor"))]),
                file("c.rs", 2, &[(Warning, Some("fallback_only"))]),
                file("d.rs", 1, &[]),
            ],
            3,
        ),
        ("no nodes and a no_extractor warning", vec![file("a.rs", 0, &[(Warning, Some("no_extractor"))])], 1),
        (
            "a no_extractor file and a parse_error file",
            vec![
                file("a.rs", 0, &[(Warning, Some("no_extractor"))]),
                file("b.rs", 3, &[(Warning, Some("parse_error"))]),
            ],
            2,
        ),
        (
            "no nodes, a no_extractor entry and an error",
            vec![file("a.rs", 0, &[(Warning, Some("no_extractor")), (Error, None)])],
            1,
        ),
    ];
    let mut failures = Vec::new();
    for (case, records, expected) in rows {
        if case != case_name { continue; }
        let files = Files { records, metadata: BTreeMap::new(), metadata_error: false };
        let actual = stored_not_indexed_count(&files, &files).unwrap();
        if actual != expected {
            failures.push(format!("{case}: expected {expected}, got {actual}"));
        }
    }
    for (case, metadata, expected) in [
        ("both", vec![("not_indexed_ignored_paths", "3"), ("not_indexed_passed_over", "2")], 6),
        ("ignored only", vec![("not_indexed_ignored_paths", "3")], 4),
        ("passed over only", vec![("not_indexed_passed_over", "2")], 3),
        ("non-numeric", vec![("not_indexed_ignored_paths", "x"), ("not_indexed_passed_over", "2")], 3),
        ("negative", vec![("not_indexed_ignored_paths", "3"), ("not_indexed_passed_over", "-1")], 4),
        ("empty", vec![("not_indexed_ignored_paths", ""), ("not_indexed_passed_over", "2")], 3),
    ] {
        if case != case_name { continue; }
        let files = Files {
            records: vec![file("a.rs", 0, &[])],
            metadata: metadata.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            metadata_error: false,
        };
        match stored_not_indexed_count(&files, &files) {
            Ok(actual) if actual == expected => {},
            other => failures.push(format!("{case}: expected {expected}, got {other:?}")),
        }
    }
    let files = Files { records: Vec::new(), metadata: BTreeMap::new(), metadata_error: true };
    if case_name == "metadata error" && !matches!(stored_not_indexed_count(&files, &files), Err(StoreError::ReadOnly)) {
        failures.push("metadata error was not returned".to_string());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

macro_rules! rows {
    ($($name:ident: $case:literal),+ $(,)?) => {
        $(#[test] fn $name() { counts_failed_parse_no_extractor_and_fallback_only_files_once_each($case); })+
    };
}
rows!(
    nodes_uncoded_error: "nodes and an uncoded error",
    no_nodes_no_errors: "no nodes and no errors",
    nodes_parse_error: "nodes and a parse_error",
    parser_error: "a parser_error",
    mix: "a mix",
    nodes_fallback: "nodes and fallback only",
    no_nodes_fallback: "no nodes and fallback only",
    fallback_parse_error: "fallback and parse error",
    fallback_no_extractor: "fallback and no extractor",
    disjoint_counts: "failed parse, no extractor, fallback and clean",
    no_nodes_no_extractor: "no nodes and a no_extractor warning",
    no_extractor_parse_error: "a no_extractor file and a parse_error file",
    no_extractor_uncoded_error: "no nodes, a no_extractor entry and an error",
    both_metadata: "both",
    ignored_only: "ignored only",
    passed_over_only: "passed over only",
    non_numeric: "non-numeric",
    negative: "negative",
    empty: "empty",
    metadata_error: "metadata error",
);
