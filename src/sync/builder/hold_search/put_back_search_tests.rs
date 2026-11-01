use super::super::builder_test_support::{idle_shared, repo};
use super::super::hold::Hold;
use super::put_back_search::put_back_search;
use crate::store::location::database_path;
use crate::tools::search::corpus::SearchWriter;

fn writer(name: &str) -> SearchWriter {
    let db = database_path(&repo(name));
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    SearchWriter::open(&db).unwrap()
}

#[test]
fn the_writer_goes_back_to_the_hold_it_came_from() {
    let (shared, _) = idle_shared("put-back-search");
    shared.lock().holds.insert("r".into(), Hold::opening(3));
    put_back_search(&shared, "r", 3, Some(writer("put-back-search-repo")));
    assert!(shared.lock().holds["r"].search.is_some());
}

#[test]
fn a_released_or_replaced_hold_does_not_get_it() {
    let (shared, _) = idle_shared("put-back-search-gone");
    let mut closed = Hold::opening(3);
    closed.closed = true;
    shared.lock().holds.insert("closed".into(), closed);
    shared.lock().holds.insert("newer".into(), Hold::opening(4));
    put_back_search(&shared, "closed", 3, Some(writer("put-back-search-closed")));
    put_back_search(&shared, "newer", 3, Some(writer("put-back-search-newer")));
    put_back_search(&shared, "missing", 3, Some(writer("put-back-search-missing")));
    let state = shared.lock();
    assert!(state.holds["closed"].search.is_none() && state.holds["newer"].search.is_none());
}
