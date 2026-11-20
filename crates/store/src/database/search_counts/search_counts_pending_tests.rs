use crate::database::test_store::writer;
use super::search_counts_pending::search_counts_pending;

#[test]
fn pending_reports_presence_and_absence_of_flag() {
    let (_dir, store) = writer("counts-pending-query");
    let db = rusqlite::Connection::open(store.path()).unwrap();
    db.execute("DELETE FROM project_metadata WHERE key = 'search_counts_pending'", []).unwrap();
    assert!(!search_counts_pending(store.rows().as_ref()).unwrap());
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    assert!(search_counts_pending(store.rows().as_ref()).unwrap());
}
