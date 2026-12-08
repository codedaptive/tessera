use super::super::builder_test_support::repo;
use ::index::project_index::settle_search;
use ::store::location::database_path;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;

#[test]
fn a_writer_whose_sidecar_kept_up_is_kept() {
    let root = repo("settle-search-kept");
    let db = database_path(&root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[]).unwrap();
    let (kept, warning) = settle_search(Some(writer), &db, false);
    assert!(kept.is_some() && warning.is_none());
    assert!(search_sidecar_path(&db).is_file());
}

#[test]
fn rit_a_sidecar_that_fell_behind_is_discarded_and_its_writer_dropped() {
    let root = repo("settle-search-discarded");
    let db = database_path(&root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[]).unwrap();
    assert!(search_sidecar_path(&db).is_file());
    let (kept, warning) = settle_search(Some(writer), &db, true);
    assert!(kept.is_none() && warning.is_none());
    assert!(!search_sidecar_path(&db).exists(), "the next open rebuilds it");
}

#[test]
fn no_writer_settles_to_nothing() {
    let root = repo("settle-search-none");
    let db = database_path(&root);
    let (kept, warning) = settle_search(None, &db, true);
    assert!(kept.is_none() && warning.is_none());
}
