use super::super::builder_test_support::{indexed_repo, node_id, search_ids};
use super::open_hold_search::open_hold_search;
use crate::store::location::database_path;
use crate::store::Store;
use crate::tools::search::corpus::{search_sidecar_path, SearchWriter};

#[test]
fn a_root_with_no_sidecar_gets_one_rebuilt_from_its_index() {
    let root = indexed_repo("open-hold-search");
    let db = database_path(&root);
    assert_eq!(search_ids(&root, "a"), None, "the index was built with no sidecar");
    let store = Store::open_writer(&db).unwrap();
    let (writer, warning) = open_hold_search(&store, &db);
    assert!(writer.is_some());
    assert_eq!(warning, None);
    assert!(search_sidecar_path(&db).is_file());
    assert!(search_ids(&root, "a").unwrap().contains(&node_id(&root, "src/a.rs", "a")));
}

#[test]
fn a_sidecar_already_there_is_opened_and_checked() {
    let root = indexed_repo("open-hold-search-there");
    let db = database_path(&root);
    SearchWriter::open(&db).unwrap().rebuild(&[]).unwrap();
    let store = Store::open_writer(&db).unwrap();
    let (writer, warning) = open_hold_search(&store, &db);
    assert!(writer.is_some() && warning.is_none());
    // The startup check's own tests (`check_search_tests`) prove the rebuild on a stamp that differs; this sidecar's
    // writer keeps no stamp yet, so it is taken as it is.
    assert_eq!(search_ids(&root, "a"), Some(vec![]), "not rebuilt");
}

#[test]
fn a_sidecar_that_cannot_open_is_a_warning_and_no_writer() {
    let root = indexed_repo("open-hold-search-blocked");
    let db = database_path(&root);
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
    let store = Store::open_writer(&db).unwrap();
    let (writer, warning) = open_hold_search(&store, &db);
    assert!(writer.is_none());
    let warning = warning.unwrap();
    assert!(warning.starts_with("search sidecar: open failed"), "{warning}");
}
