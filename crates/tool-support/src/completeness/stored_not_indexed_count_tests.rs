use ::shared::{ExtractionError, FileRecord, Language, Node, Severity};
use ::store::{DominantFileResult, FileReads, StoreError};

use super::*;

/// The file records a test hands `stored_not_indexed_count`. The trait defaults for `failed_parse_count`,
/// `no_extractor_count`, and `fallback_only_count` apply store's per-file rules over `all_files`.
struct Files(Vec<FileRecord>);

impl FileReads for Files {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        Ok(self.0.clone())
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

#[test]
fn counts_failed_parse_no_extractor_and_fallback_only_files_once_each() {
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
        let actual = stored_not_indexed_count(&Files(records)).unwrap();
        if actual != expected {
            failures.push(format!("{case}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
