//! `Store::set_metadata`: set and replace.

mod integration {
    use crate::database::test_store::writer;

    #[test]
    fn zit_a_second_set_replaces_the_first() {
        let (_dir, store) = writer("set-metadata");
        store.set_metadata("k", "one", 1).expect("set");
        store.set_metadata("k", "two", 2).expect("set");
        assert_eq!(store.metadata("k").expect("read"), Some("two".into()));
    }
}
