//! `LayeredStore::require_current_pin`: current only while the pin equals the base's content revision.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::database::{IndexLayer, StoreBatch, StoreError};
    use crate::LayeredStore;

    #[test]
    fn zit_a_matching_pin_is_current() {
        let (dir, base) = writer("pin-current");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert!(layer.require_current_pin().is_ok());
    }

    #[test]
    fn zit_another_pin_is_stale_with_both_revisions() {
        let (dir, base) = writer("pin-other");
        base.write_batch(&StoreBatch { files: &[file("a.ts", "a")], ..Default::default() }).unwrap();
        let revision = base.content_revision().unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), revision + 1).unwrap();
        assert!(matches!(layer.require_current_pin(),
            Err(StoreError::StaleLayer { pinned: Some(p), base: b }) if p == revision + 1 && b == revision));
    }

    #[test]
    fn zit_no_pin_is_stale() {
        let (dir, base) = writer("pin-none");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let revision = IndexLayer::content_revision(layer.base.as_ref()).unwrap();
        layer.clear_overlay().unwrap();
        assert!(matches!(layer.require_current_pin(),
            Err(StoreError::StaleLayer { pinned: None, base: b }) if b == revision));
    }
}
