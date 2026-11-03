use persistence_kit::{SchemaDeclaration, Storage};

use super::search_writer::SearchWriter;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::corpus_test_support::meta_of;
use crate::tools::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::tools::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::tools::search::corpus::sidecar_storage::sidecar_storage;

#[test]
fn opening_creates_the_sidecar_and_its_delta_with_no_corpus() {
    let dir = TempDir::new("writer-open");
    let writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    assert_eq!(writer.sidecar, dir.join("tessera-search.db"));
    assert!(dir.join("tessera-search.db").is_file());
    assert!(dir.join("tessera-search-delta.db").is_file());
    assert_eq!(meta_of(&writer.sidecar), None);
}

#[test]
fn a_sidecar_a_newer_tessera_wrote_is_refused() {
    let dir = TempDir::new("writer-open-newer");
    let storage = sidecar_storage(&dir.join("tessera-search.db"), 1.0).unwrap();
    let newer = SchemaDeclaration::new(SEARCH_KIT_ID, SEARCH_SCHEMA_VERSION + 1, vec![]);
    storage.open(&newer).unwrap();
    drop(storage);
    let Err(err) = SearchWriter::open(&dir.join("tessera.db")) else {
        panic!("a newer sidecar opened");
    };
    assert!(err.contains("newer"), "{err}");
}
