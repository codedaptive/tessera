mod integration {
    use crate::database::test_store::writer;
    use crate::database::IndexLayer;
    use crate::LayeredStore;

    #[test]
    fn zit_base_accepts_both_store_and_layered_store_in_a_three_deep_stack() {
        let (dir, base) = writer("overlay-stack");
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let middle_revision = IndexLayer::content_revision(&middle).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        assert_eq!(top.base_pin().unwrap(), Some(middle_revision));
    }
}
