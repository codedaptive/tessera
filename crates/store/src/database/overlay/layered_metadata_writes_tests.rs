use crate::{IndexWrite, LayeredStore};

#[test]
fn layered_store_implements_index_write() {
    fn accepts_index_write<T: IndexWrite>() {}
    accepts_index_write::<LayeredStore>();
}

mod integration {
    use crate::database::test_store::writer;
    use crate::{LayeredStore, MetadataWrites, Store};

    #[test]
    fn zit_metadata_write_only_changes_overlay() {
        let (dir, base) = writer("write-local-metadata");
        base.set_metadata("example", "base", 1).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        MetadataWrites::set_metadata(&layer, "example", "overlay", 2).unwrap();
        let base = Store::open_reader(layer.base.layer_id().path()).unwrap();
        assert_eq!(base.metadata("example").unwrap(), Some("base".into()));
        assert_eq!(layer.overlay.metadata("example").unwrap(), Some("overlay".into()));
    }
}
