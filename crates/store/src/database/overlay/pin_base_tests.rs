mod integration {
    use crate::database::test_store::writer;
    use crate::LayeredStore;

    #[test]
    fn zit_pin_base_replaces_the_stored_pin() {
        let (dir, base) = writer("overlay-pin");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.pin_base(81).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(81));
        let revision = layer.overlay.revision().unwrap();
        let content = layer.overlay.content_revision().unwrap();
        layer.pin_base(92).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(92));
        assert_eq!(layer.overlay.revision().unwrap(), revision + 1, "the pin commit moves the overlay's revision");
        assert_eq!(layer.overlay.content_revision().unwrap(), content, "and not its content revision");
    }
}
