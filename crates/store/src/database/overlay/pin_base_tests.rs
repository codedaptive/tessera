mod integration {
    use crate::database::test_store::writer;
    use crate::LayeredStore;

    #[test]
    fn zit_pin_base_replaces_the_stored_pin() {
        let (dir, base) = writer("overlay-pin");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.pin_base(81).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(81));
        layer.pin_base(92).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(92));
    }
}
