mod integration {
    use super::super::ResolverPool;
    use ::resolve_base::test_support::TempStore;

    #[test]
    fn zit_missing_database_refuses_to_start() {
        let t = TempStore::new("pool-missing");
        std::thread::scope(|scope| {
            assert!(ResolverPool::start(scope, &t.root().join("missing.db"), &t.root(), 2).is_none());
        });
    }
}
