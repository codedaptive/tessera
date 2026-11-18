mod integration {
    use super::super::parallel_resolve::ParallelResolve;
    use super::super::parallel_test_support::{pending, project, sequential, snapshot};
    use super::super::resolve_store_references_parallel::resolve_store_references_parallel;

    #[test]
    fn zit_public_driver_falls_back_on_single_worker_or_gate_miss() {
        let expected_store = project("public-sequential");
        let original = pending(&expected_store);
        let expected = sequential(&expected_store, 7);
        for (workers, min_refs) in [(1, 0), (2, usize::MAX)] {
            let t = project("public-fallback");
            let actual = resolve_store_references_parallel(&t.store, &t.root(), ParallelResolve { workers, chunk: 1, min_refs }, 7, &mut |_| {}).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(snapshot(&t, &original), snapshot(&expected_store, &original));
        }
    }
}
