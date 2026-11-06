use persistence_kit::Storage;

use super::file_identity::file_identity;
use super::refresh_view::refresh_view;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::corpus_test_support::node;
use crate::tools::search::corpus::read_search_meta::read_search_meta;
use crate::tools::search::corpus::search_sidecar_path;
use crate::tools::search::corpus::sidecar_storage::sidecar_storage;
use crate::tools::search::corpus::write_search_meta::write_search_meta;
use crate::tools::search::corpus::SearchWriter;

#[test]
fn unchanged_generations_keep_the_view_and_a_new_delta_generation_reloads_it() {
    let dir = TempDir::new("refresh-view");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    let sidecar = search_sidecar_path(&dir.join("tessera.db"));
    let identity = file_identity(&sidecar).unwrap();
    let rows = sidecar_storage(&sidecar, 1.0).unwrap().row_store();
    let mut view = None;
    refresh_view(&sidecar, identity, rows.as_ref(), &mut view).unwrap();
    assert!(view.as_ref().unwrap().delta_live.is_empty());

    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "y", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    let fresh = refresh_view(&sidecar, identity, rows.as_ref(), &mut view).unwrap();
    assert!(fresh.delta_live.contains("n2"));
    assert_eq!(fresh.meta.delta_generation, 2);
}

#[test]
fn a_base_generation_with_no_file_is_an_error_after_every_attempt() {
    let dir = TempDir::new("refresh-view-no-base");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    let sidecar = search_sidecar_path(&dir.join("tessera.db"));
    let rows = sidecar_storage(&sidecar, 1.0).unwrap().row_store();
    let mut meta = read_search_meta(rows.as_ref()).unwrap().unwrap();
    meta.base_generation = 9;
    write_search_meta(rows.as_ref(), &meta).unwrap();
    let mut view = None;
    let identity = file_identity(&sidecar).unwrap();
    let Err(err) = refresh_view(&sidecar, identity, rows.as_ref(), &mut view) else {
        panic!("a base with no file refreshed");
    };
    assert!(err.contains("changed during each"), "{err}");
    assert!(view.is_none());
    assert!(
        !dir.join("tessera-search-base-9.db").exists(),
        "the reader created no base"
    );
}
