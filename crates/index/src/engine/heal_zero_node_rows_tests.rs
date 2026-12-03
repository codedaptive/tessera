use super::engine_test_support::{hand_store, node};
use super::heal_zero_node_rows::heal_zero_node_rows;
use ::shared::{ExtractionError, FileRecord, Language, Severity};
use ::store::{Store, StoreBatch};

fn record(path: &str, language: Language, node_count: u32, errors: Option<Vec<ExtractionError>>) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("hash of {path}"),
        language,
        size: 10,
        modified_at: 100,
        indexed_at: 1,
        node_count,
        errors,
        generated: Some(false),
    }
}

fn skip_marker() -> ExtractionError {
    ExtractionError {
        message: "file too large".into(),
        file_path: None,
        line: None,
        column: None,
        severity: Severity::Error,
        code: None,
    }
}

fn paths(store: &Store) -> Vec<String> {
    store.all_files().unwrap().into_iter().map(|f| f.path).collect()
}

#[test]
fn rit_only_error_free_zero_node_rows_of_symbol_languages_are_deleted() {
    let (_dir, store) = hand_store("heal-zero-node-rows", &[node("full", "full.rs", "full", 1)], &[]);
    let records = [
        record("wiped.py", Language::Python, 0, None),
        record("no-errors.rs", Language::Rust, 0, Some(Vec::new())),
        record("skipped.rs", Language::Rust, 0, Some(vec![skip_marker()])),
        record("config.yaml", Language::Yaml, 0, None),
        record("page.twig", Language::Twig, 0, None),
        record("app.properties", Language::Properties, 0, None),
        record("full.rs", Language::Rust, 1, None),
    ];
    store.write_batch(&StoreBatch { files: &records, ..StoreBatch::default() }).unwrap();
    assert_eq!(heal_zero_node_rows(&store).unwrap(), ["no-errors.rs", "wiped.py"]);
    assert_eq!(paths(&store), ["app.properties", "config.yaml", "full.rs", "page.twig", "skipped.rs"]);
    assert_eq!(store.nodes_by_file("full.rs").unwrap().len(), 1, "a row with nodes keeps them");
    assert_eq!(store.file_by_path("skipped.rs").unwrap().unwrap().errors, Some(vec![skip_marker()]));
}

#[test]
fn rit_a_store_with_nothing_to_heal_deletes_nothing() {
    let (_dir, store) = hand_store("heal-zero-node-rows-none", &[], &[]);
    let records = [record("full.rs", Language::Rust, 3, None), record("config.yaml", Language::Yaml, 0, None)];
    store.write_batch(&StoreBatch { files: &records, ..StoreBatch::default() }).unwrap();
    let revision = store.revision().unwrap();
    assert_eq!(heal_zero_node_rows(&store).unwrap(), Vec::<String>::new());
    assert_eq!(paths(&store), ["config.yaml", "full.rs"]);
    assert_eq!(store.revision().unwrap(), revision, "no delete was committed");
}

#[test]
fn rit_a_store_that_cannot_write_returns_its_error() {
    let (dir, writer) = hand_store("heal-zero-node-rows-reader", &[], &[]);
    let wiped = [record("wiped.py", Language::Python, 0, None)];
    writer.write_batch(&StoreBatch { files: &wiped, ..StoreBatch::default() }).unwrap();
    let reader = Store::open_reader(&dir.join("index.db")).unwrap();
    assert!(heal_zero_node_rows(&reader).is_err(), "a reader refuses the delete");
    assert_eq!(paths(&writer), ["wiped.py"]);
}
