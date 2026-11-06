use persistence_kit::{SchemaDeclaration, Storage};

use super::search_reader::SearchReader;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::corpus_test_support::node;
use crate::tools::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::tools::search::corpus::sidecar_storage::sidecar_storage;
use crate::tools::search::corpus::SearchWriter;

#[test]
fn a_missing_sidecar_is_no_sidecar_and_is_not_created() {
    let dir = TempDir::new("reader-open-missing");
    assert!(SearchReader::open(&dir.join("tessera.db"))
        .unwrap()
        .is_none());
    assert!(!dir.join("tessera-search.db").exists());
}

#[test]
fn a_sidecar_with_no_corpus_yet_is_no_sidecar() {
    let dir = TempDir::new("reader-open-empty");
    let _writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    assert!(SearchReader::open(&dir.join("tessera.db"))
        .unwrap()
        .is_none());
}

#[test]
fn a_sidecar_of_another_version_is_no_sidecar() {
    let dir = TempDir::new("reader-open-version");
    let storage = sidecar_storage(&dir.join("tessera-search.db"), 1.0).unwrap();
    storage
        .open(&SchemaDeclaration::new(SEARCH_KIT_ID, 99, vec![]))
        .unwrap();
    drop(storage);
    assert!(SearchReader::open(&dir.join("tessera.db"))
        .unwrap()
        .is_none());
}

#[test]
fn a_rebuilt_sidecar_opens_at_its_generations() {
    let dir = TempDir::new("reader-open");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    let reader = SearchReader::open(&dir.join("tessera.db"))
        .unwrap()
        .unwrap();
    let view = reader.view.as_ref().unwrap();
    assert_eq!(
        (view.meta.base_generation, view.meta.delta_generation),
        (1, 1)
    );
    assert!(view.base.is_some() && view.delta.is_some());
}
