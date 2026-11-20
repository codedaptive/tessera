mod integration {
    use crate::database::test_store::writer;
    use crate::StoreError;

    #[test]
    fn zit_passes_without_the_pending_flag() {
        let (_dir, store) = writer("require-counts-ready");
        assert!(store.require_search_counts().is_ok());
    }

    #[test]
    fn zit_refuses_while_the_backfill_is_pending() {
        let (_dir, store) = writer("require-counts-pending");
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        match store.require_search_counts() {
            Err(StoreError::Unreadable { path, reason }) => {
                assert_eq!(path, store.path());
                assert!(reason.contains("pending") && reason.contains("backfill"), "{reason}");
            }
            other => panic!("expected a pending backfill error: {other:?}"),
        }
    }
}
