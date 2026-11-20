//! `Store::open_layer_writer`: an overlay open needs an overlay, and a refused file is left unwritten.

mod integration {
    use std::time::Duration;

    use crate::database::test_store::{seeded, writer};
    use crate::database::{Store, StoreError};
    use crate::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
    use crate::test_dir::TestDir;

    const WAIT: Duration = Duration::from_millis(10);

    #[test]
    fn zit_an_overlay_open_accepts_a_file_marked_overlay() {
        let (_dir, store) = seeded("layer-writer-overlay");
        let path = store.path().to_path_buf();
        store.set_metadata(LAYER_KIND_KEY, LAYER_KIND_OVERLAY, 1).unwrap();
        drop(store);
        let reopened = Store::open_layer_writer(&path, WAIT, true).unwrap();
        assert_eq!(reopened.counts().unwrap().nodes, 3);
    }

    #[test]
    fn zit_an_overlay_open_refuses_an_index() {
        let (_dir, store) = writer("layer-writer-index");
        let path = store.path().to_path_buf();
        drop(store);
        assert!(matches!(Store::open_layer_writer(&path, WAIT, true),
            Err(StoreError::NotAnOverlay { path: p }) if p == path));
    }

    #[test]
    fn zit_a_refused_new_file_gets_no_store_tables() {
        let dir = TestDir::new("layer-writer-new");
        let path = dir.join("new.db");
        assert!(matches!(Store::open_layer_writer(&path, WAIT, true),
            Err(StoreError::NotAnOverlay { path: p }) if p == path));
        let raw = rusqlite::Connection::open(&path).unwrap();
        let tables: i64 = raw
            .query_row("SELECT count(*) FROM sqlite_master WHERE name = 'project_metadata'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(tables, 0);
    }
}
