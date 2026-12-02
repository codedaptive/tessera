//! `LayeredStore::completion`: the overlay's own state, never the base's, refused on a stale pin.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{IndexCompletion, LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_layered_completion() {
        let (dir, base) = writer("layered-completion");
        base.begin_index_job(1).unwrap();
        let base_path = base.path().to_path_buf();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        // (case, overlay count, overlay mark, expected)
        for (case, count, marked, expected) in [
            ("neither", None, false, IndexCompletion::Unrecorded),
            ("count", Some("2"), false, IndexCompletion::Complete),
            ("count-and-mark", Some("2"), true, IndexCompletion::Incomplete),
        ] {
            if let Some(count) = count {
                layer.overlay.set_metadata("write_count", count, 1).unwrap();
            }
            if marked {
                layer.overlay.set_metadata("index_incomplete", "3", 3).unwrap();
            }
            assert_eq!(layer.completion().unwrap(), expected, "{case}");
        }
        let base_writer = Store::open_writer(&base_path).unwrap();
        base_writer.write_batch(&StoreBatch { files: &[file("moved.ts", "v1")], ..Default::default() }).unwrap();
        assert!(matches!(layer.completion(), Err(StoreError::StaleLayer { .. })));
    }
}
