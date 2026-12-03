use super::fake_orphans_store_tests::{node, FakeStore};
use super::orphans_completeness::orphans_completeness;
use crate::report::{GuessEdge, GuessedEntry, OrphanEntry, OrphansReport};
use shared::{ExtractionError, FileRecord, Language, Node, Severity, Visibility};
use std::collections::HashMap;
use store::{DominantFileResult, FileReads, StoreError};
use tool_support::completeness::ReasonKind;

/// File records whose `errors` say which files failed to parse; only `all_files` is read.
pub(super) struct Files(pub Vec<FileRecord>);

impl FileReads for Files {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { Ok(self.0.clone()) }
    fn file_by_path(&self, _: &str) -> Result<Option<FileRecord>, StoreError> { Ok(None) }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { Ok(vec![]) }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, StoreError> { Ok(vec![]) }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { Ok(None) }
}

/// A file record; `failed` gives it one extraction error.
pub(super) fn record(path: &str, failed: bool) -> FileRecord {
    let error = ExtractionError { message: "parse failed".into(), file_path: None, line: None, column: None, severity: Severity::Error, code: None };
    FileRecord { path: path.into(), content_hash: "h".into(), language: Language::Rust, size: 1, modified_at: 0, indexed_at: 0, node_count: 0, errors: failed.then(|| vec![error]), generated: Some(false) }
}

fn entry(id: &str, kind: &str, path: &str) -> OrphanEntry {
    OrphanEntry { id: id.into(), name: id.into(), kind: kind.into(), path: path.into(), span: "L1-L2".into(), external_conformances: None }
}

fn guess(kind: &str, resolved_by: &str, source_path: &str) -> GuessEdge {
    GuessEdge { source: "s".into(), source_name: "s".into(), source_path: source_path.into(), line: 1, kind: kind.into(), resolved_by: Some(resolved_by.into()), confidence: Some(0.5) }
}

fn guessed(e: OrphanEntry, edges: Vec<GuessEdge>, unresolved_count: usize) -> GuessedEntry {
    GuessedEntry { entry: e, edge_count: edges.len(), edges, unresolved: vec![], mentions: vec![], unresolved_count, mention_count: 0 }
}

#[test]
fn orphans_completeness_reasons() {
    let store = FakeStore { nodes: vec![
        node("m", "m", "method", "src/m.rs", 1, 2, "rust"),
        node("g", "g", "function", "src/g.rs", 1, 2, "rust"),
        node("f", "f", "function", "f.py", 1, 2, "python"),
        node("h", "h", "function", "src/h.rs", 1, 2, "rust"),
        node("I", "I", "interface", "I.java", 1, 9, "java"),
        node("C", "C", "class", "C.java", 1, 9, "java"),
        node("T", "T", "trait", "src/t.rs", 1, 9, "rust"),
        node("S", "S", "struct", "src/s.rs", 1, 9, "rust"),
        node("jp", "jp", "method", "I.java", 2, 3, "java"),
        node("jc", "jc", "method", "C.java", 2, 3, "java"),
        node("jv", "jv", "method", "C.java", 4, 5, "java"),
        node("js", "js", "method", "C.java", 6, 7, "java"),
        node("rp", "rp", "method", "src/t.rs", 2, 3, "rust"),
        node("ri", "ri", "method", "src/s.rs", 2, 3, "rust"),
    ], parents: HashMap::from([
        ("jp".into(), vec!["I".into()]),
        ("jc".into(), vec!["C".into()]),
        ("jv".into(), vec!["C".into()]),
        ("js".into(), vec!["C".into()]),
        ("rp".into(), vec!["T".into()]),
        ("ri".into(), vec!["S".into()]),
    ]), modifiers: HashMap::from([
        ("jp".into(), (Some(Visibility::Private), Some(false))),
        ("jc".into(), (Some(Visibility::Private), Some(false))),
        ("jv".into(), (Some(Visibility::Public), Some(false))),
        ("js".into(), (Some(Visibility::Public), Some(true))),
        ("rp".into(), (Some(Visibility::Public), None)),
        ("ri".into(), (Some(Visibility::Public), None)),
    ]), ..Default::default() };
    let methods = ["jp", "jc", "jv", "js", "rp", "ri"].map(|id| entry(id, "method", "x"));
    let full = OrphansReport {
        orphans: vec![entry("m", "method", "src/m.rs"), entry("g", "function", "src/g.rs")],
        guessed: vec![
            guessed(entry("f", "function", "f.py"), vec![guess("calls", "fuzzy", "other.py")], 2),
            guessed(entry("h", "function", "src/h.rs"), vec![
                guess("calls", "exact-match", "src/h.rs"),
                guess("calls", "exact-match", "src/other.rs"),
                guess("references", "fuzzy", "src/other.rs"),
            ], 1),
            guessed(entry("k", "variable", "src/k.rs"), vec![], 0),
        ],
        ..Default::default()
    };
    let rows: Vec<(&str, OrphansReport, Vec<FileRecord>, Vec<(ReasonKind, &str)>)> = vec![
        ("nothing applies", OrphansReport::default(), vec![record("a.rs", false)], vec![]),
        ("every reason", full, vec![record("a.rs", true), record("b.rs", false)], vec![
            (ReasonKind::Unresolved, "3 unresolved references named f, h"),
            (ReasonKind::NameOnly, "2 edges bound by name only"),
            (ReasonKind::Dynamic, "dynamic dispatch can reach m"),
            (ReasonKind::NotIndexed, "1 file failed to parse"),
        ]),
        ("a method with no detail is reachable", OrphansReport { orphans: vec![entry("x", "method", "x.rs")], ..Default::default() }, vec![], vec![
            (ReasonKind::Dynamic, "dynamic dispatch can reach x"),
        ]),
        ("methods by modifiers and owners", OrphansReport { orphans: methods.to_vec(), ..Default::default() }, vec![], vec![
            (ReasonKind::Dynamic, "dynamic dispatch can reach jp, jv, rp"),
        ]),
    ];
    for (name, report, files, expected) in rows {
        let got = orphans_completeness(&report, &store, &Files(files)).unwrap();
        let got: Vec<(ReasonKind, &str)> = got.reasons.iter().map(|r| (r.kind, r.detail.as_str())).collect();
        assert_eq!(got, expected, "{name}");
    }
}
