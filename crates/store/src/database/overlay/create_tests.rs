use crate::LayeredStore;

#[test]
fn layered_store_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<LayeredStore>();
}

mod integration {
    use crate::database::test_store::{seeded, writer};
    use crate::database::{Store, StoreError};
    use crate::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
    use crate::LayeredStore;

    #[test]
    fn zit_create_makes_an_overlay_and_pins_the_base_revision() {
        let (dir, base) = seeded("overlay-create");
        let revision = base.content_revision().unwrap();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        assert!(path.is_file());
        assert_eq!(layer.base_pin().unwrap(), Some(revision));
        let raw = rusqlite::Connection::open(&path).unwrap();
        let kind: String = raw.query_row(
            "SELECT value FROM project_metadata WHERE key = ?1", [LAYER_KIND_KEY], |r| r.get(0),
        ).unwrap();
        assert_eq!(kind, LAYER_KIND_OVERLAY);
    }

    #[test]
    fn zit_create_refuses_an_existing_index_without_changing_its_rows_or_kind() {
        let (_index_dir, index) = seeded("overlay-existing-index");
        let path = index.path().to_path_buf();
        drop(index);
        let (_base_dir, base) = writer("overlay-existing-index-base");
        assert!(matches!(LayeredStore::create(&path, Box::new(base)),
            Err(StoreError::LayerExists { path: p }) if p == path));
        let reader = Store::open_reader(&path).unwrap();
        assert_eq!(reader.counts().unwrap().nodes, 3);
        assert_eq!(reader.metadata(LAYER_KIND_KEY).unwrap(), None);
    }

    #[test]
    fn zit_create_refuses_an_existing_overlay_without_changing_its_pin() {
        let (dir, base) = writer("overlay-existing-layer");
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        layer.pin_base(73).unwrap();
        drop(layer);
        let (_other_dir, other) = writer("overlay-existing-other");
        assert!(matches!(LayeredStore::create(&path, Box::new(other)),
            Err(StoreError::LayerExists { path: p }) if p == path));
        let (_reopen_dir, reopen_base) = writer("overlay-existing-reopen");
        let reopened = LayeredStore::open(&path, Box::new(reopen_base)).unwrap();
        assert_eq!(reopened.base_pin().unwrap(), Some(73));
    }
}
