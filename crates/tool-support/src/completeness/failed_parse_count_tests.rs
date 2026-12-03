use ::shared::{ExtractionError, FileRecord, Language, Node, Severity};
use ::store::{DominantFileResult, FileReads, StoreError};

use super::*;

/// The file records a test hands `failed_parse_count`; only `all_files` is read.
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

/// A file record carrying one extraction error per severity in `errors`.
fn file(path: &str, errors: Option<&[Severity]>) -> FileRecord {
    let error = |severity: &Severity| ExtractionError {
        message: "parse failed".to_string(),
        file_path: None,
        line: None,
        column: None,
        severity: *severity,
        code: None,
    };
    FileRecord {
        path: path.to_string(),
        content_hash: "h".to_string(),
        language: Language::Rust,
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: errors.map(|severities| severities.iter().map(error).collect()),
        generated: Some(false),
    }
}

#[test]
fn counts_files_with_an_error_severity_extraction_error() {
    use Severity::{Error, Warning};
    let rows = [
        (vec![], 0),
        (vec![file("a.rs", None), file("b.rs", Some(&[]))], 0),
        (vec![file("a.rs", Some(&[Error])), file("b.rs", None), file("c.rs", Some(&[Error, Error, Error])), file("d.rs", Some(&[]))], 2),
        (vec![file("w.rs", Some(&[Warning])), file("ww.rs", Some(&[Warning, Warning]))], 0),
        (vec![file("w.rs", Some(&[Warning])), file("m.rs", Some(&[Warning, Error]))], 1),
    ];
    for (records, expected) in rows {
        assert_eq!(failed_parse_count(&Files(records)).unwrap(), expected);
    }
}
