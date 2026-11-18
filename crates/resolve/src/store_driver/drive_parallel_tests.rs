mod integration {
    use super::super::drive_parallel::drive_parallel;
    use super::super::parallel_resolve::ParallelResolve;
    use super::super::parallel_test_support::{pending, project, sequential, snapshot};
    use super::super::resolver_pool::ResolverPool;
    use super::super::resolver_pool::failing_pool_test_support::start_failing;
    use ::extract::extract_file;
    use ::resolve_base::test_support::TempStore;
    use ::shared::{FileRecord, Language};
    use ::store::StoreBatch;
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

    fn calls_project(name: &str) -> TempStore {
        let t = TempStore::new(name);
        let path = "calls.rs";
        let content = "fn alpha() {}\nfn beta() {}\nfn caller() { alpha(); beta(); missing(); absent(); }\n";
        t.write(path, content);
        let mut found = extract_file(path, content, Language::Rust).unwrap();
        for r in &mut found.unresolved_references {
            r.file_path = Some(path.into());
            r.language = Some(Language::Rust);
        }
        let file = FileRecord { path: path.into(), content_hash: "h".into(), language: Language::Rust, size: content.len() as u64, modified_at: 0, indexed_at: 0, node_count: found.nodes.len() as u32, errors: None, generated: None };
        t.store.write_batch(&StoreBatch { nodes: &found.nodes, edges: &found.edges, references: &found.unresolved_references, files: &[file] }).unwrap();
        assert!(t.store.pending_references_after(0, 100, Some(true)).unwrap().is_empty());
        assert!(t.store.pending_references_after(0, 100, Some(false)).unwrap().len() >= 4);
        t
    }

    fn check_chunk_failure(fail_at: usize) {
        let expected_store = calls_project("failure-sequential");
        let original = pending(&expected_store);
        let expected = sequential(&expected_store, 1);
        let t = calls_project("failure-parallel");
        let root = t.root();
        let db = root.parent().unwrap().join("index/tessera.db");
        let seen = Arc::new(AtomicUsize::new(0));
        let mut progress = Vec::new();
        let actual = drive_parallel(&t.store, &root, ParallelResolve { workers: 2, chunk: 10_000, min_refs: 0 }, 1, 1,
            |scope, workers| start_failing(scope, &db, &root, workers, fail_at, Arc::clone(&seen)), &mut |n| progress.push(n)).unwrap();
        assert!(seen.load(Ordering::SeqCst) >= fail_at, "the injected failure must be reached");
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t, &original), snapshot(&expected_store, &original));
        assert_eq!(progress.last(), Some(&actual.stats.total));
        let mut previous = 0;
        for n in progress { assert!(n > previous, "{previous} -> {n}"); previous = n; }
    }

    #[test]
    fn zit_first_pooled_chunk_failure_falls_back_without_losing_results() {
        check_chunk_failure(1);
    }

    #[test]
    fn zit_later_pooled_chunk_failure_falls_back_without_losing_results() {
        check_chunk_failure(3);
    }

    #[test]
    fn zit_second_dependents_chunk_failure_falls_back_after_pipeline_candidate() {
        check_chunk_failure(2);
    }

    #[test]
    fn zit_parallel_matrix_matches_sequential_rows_and_statistics() {
        for batch_size in [1, 7, 100] {
            let expected_store = project("driver-sequential");
            let original = pending(&expected_store);
            assert!(original.len() > 7);
            let expected = sequential(&expected_store, batch_size);
            let expected_rows = snapshot(&expected_store, &original);
            for workers in [1, 2, 4] {
                for chunk in [1, 7, 10_000] {
                    let t = project("driver-parallel");
                    let root = t.root();
                    let db = root.parent().unwrap().join("index/tessera.db");
                    let actual = drive_parallel(&t.store, &root, ParallelResolve { workers, chunk, min_refs: 0 }, batch_size, 1,
                        |scope, workers| ResolverPool::start(scope, &db, &root, workers), &mut |_| {}).unwrap();
                    assert_eq!(actual, expected, "workers={workers} chunk={chunk} batch={batch_size}");
                    assert_eq!(snapshot(&t, &original), expected_rows, "workers={workers} chunk={chunk} batch={batch_size}");
                }
            }
        }
    }

    #[test]
    fn zit_prerequisite_supertype_writes_are_visible_to_later_batches() {
        let expected_store = project("supertype-sequential");
        let original = pending(&expected_store);
        assert!(original.iter().any(|r| matches!(r.reference_kind, ::shared::ReferenceKind::Edge(::shared::EdgeKind::Extends | ::shared::EdgeKind::Implements))));
        let call = original.iter().find(|r| r.reference_name.contains("inheritedOnly") && matches!(r.reference_kind, ::shared::ReferenceKind::Edge(::shared::EdgeKind::Calls))).expect("inherited call reference");
        let member = expected_store.store.nodes_by_name("inheritedOnly").unwrap().into_iter().next().expect("inherited member");
        let before = ::resolve_base::store_context::StoreContext::new(&expected_store.store, expected_store.root());
        let resolver = crate::driver::ReferenceResolver::new(&before);
        assert!(resolver.resolve_all(std::slice::from_ref(call)).resolved.is_empty(), "inherited call must need the prerequisite edge");
        let expected = sequential(&expected_store, 1);
        assert!(expected_store.store.edges_out(&call.from_node_id, &[::shared::EdgeKind::Calls]).unwrap().iter().any(|edge| edge.target == member.id), "sequential driver must resolve the inherited call");
        let t = project("supertype-parallel");
        let root = t.root();
        let db = root.parent().unwrap().join("index/tessera.db");
        let actual = drive_parallel(&t.store, &root, ParallelResolve { workers: 2, chunk: 1, min_refs: 0 }, 1, 1,
            |scope, workers| ResolverPool::start(scope, &db, &root, workers), &mut |_| {}).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t, &original), snapshot(&expected_store, &original));
    }

    fn cached_supertype_project(name: &str) -> TempStore {
        use ::shared::{EdgeKind, UnresolvedReference};

        let t = TempStore::new(name);
        let path = "chain.rs";
        let content = "struct Base;\nimpl Base { fn inherited(&self) {} }\nstruct Tool;\nimpl Tool { fn new() -> Tool { Tool } }\nfn caller() {}\n";
        t.write(path, content);
        let found = extract_file(path, content, Language::Rust).unwrap();
        let id = |name: &str| found.nodes.iter().find(|n| n.name == name).unwrap().id.clone();
        let reference = |from: &str, name: &str, kind, line| UnresolvedReference {
            from_node_id: id(from), reference_name: name.into(), reference_kind: kind,
            line, column: 0, file_path: Some(path.into()), language: Some(Language::Rust),
            candidates: None, row_id: None,
        };
        let refs = [
            reference("caller", "Tool::new().inherited", EdgeKind::Extends.into(), 1),
            reference("Tool", "Base", EdgeKind::Extends.into(), 2),
            reference("caller", "Tool::new().inherited", EdgeKind::Calls.into(), 3),
        ];
        let file = FileRecord { path: path.into(), content_hash: "h".into(), language: Language::Rust, size: content.len() as u64, modified_at: 0, indexed_at: 0, node_count: found.nodes.len() as u32, errors: None, generated: None };
        t.store.write_batch(&StoreBatch { nodes: &found.nodes, edges: &found.edges, references: &refs, files: &[file] }).unwrap();
        t
    }

    #[test]
    fn zit_pooled_worker_forgets_supertype_after_prerequisite_write() {
        use ::shared::EdgeKind;

        let expected_store = cached_supertype_project("cache-sequential");
        let original = pending(&expected_store);
        let caller = original[2].from_node_id.clone();
        let member = expected_store.store.nodes_by_name("inherited").unwrap()[0].id.clone();
        let expected = sequential(&expected_store, 1);
        assert!(expected_store.store.edges_out(&caller, &[EdgeKind::Calls]).unwrap().iter().any(|edge| edge.target == member), "the inherited call must resolve after Tool extends Base");

        let t = cached_supertype_project("cache-parallel");
        let root = t.root();
        let db = root.parent().unwrap().join("index/tessera.db");
        let actual = drive_parallel(&t.store, &root, ParallelResolve { workers: 2, chunk: 1, min_refs: 0 }, 1, 1,
            |scope, workers| ResolverPool::start(scope, &db, &root, workers), &mut |_| {}).unwrap();
        assert!(t.store.edges_out(&caller, &[EdgeKind::Calls]).unwrap().iter().any(|edge| edge.target == member), "the worker must use Tool's fresh supertype answer");
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t, &original), snapshot(&expected_store, &original));
    }

    #[test]
    fn zit_pooled_progress_is_strict_and_no_gap_exceeds_one_hundred() {
        let t = project("driver-progress");
        let template = pending(&t).into_iter().find(|r| matches!(r.reference_kind, ::shared::ReferenceKind::Edge(::shared::EdgeKind::Calls))).unwrap();
        let refs: Vec<_> = (0..230).map(|line| { let mut r = template.clone(); r.row_id = None; r.line = 1000 + line; r }).collect();
        t.store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        let root = t.root();
        let db = root.parent().unwrap().join("index/tessera.db");
        let mut progress = Vec::new();
        let out = drive_parallel(&t.store, &root, ParallelResolve { workers: 2, chunk: 500, min_refs: 0 }, 300, 1,
            |scope, workers| ResolverPool::start(scope, &db, &root, workers), &mut |n| progress.push(n)).unwrap();
        assert!(out.stats.total >= 230);
        assert_eq!(progress.last(), Some(&out.stats.total));
        let mut previous = 0;
        for n in progress { assert!(n > previous && n - previous <= 100, "{previous} -> {n}"); previous = n; }
    }

    #[test]
    fn zit_pool_start_failure_falls_back_to_sequential() {
        let expected_store = project("start-failure-sequential");
        let original = pending(&expected_store);
        let expected = sequential(&expected_store, 7);
        let t = project("start-failure-parallel");
        let root = t.root();
        let missing = root.join("no-such-directory/index.db");
        let actual = drive_parallel(&t.store, &root, ParallelResolve { workers: 2, chunk: 1, min_refs: 0 }, 7, 1,
            |scope, workers| ResolverPool::start(scope, &missing, &root, workers), &mut |_| {}).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t, &original), snapshot(&expected_store, &original));
    }

    #[test]
    fn zit_gate_miss_matches_sequential_without_starting_a_pool() {
        let expected_store = project("gate-sequential");
        let original = pending(&expected_store);
        let expected = sequential(&expected_store, 7);
        let t = project("gate-parallel");
        let root = t.root();
        let actual = drive_parallel(&t.store, &root, ParallelResolve { workers: 2, chunk: 1, min_refs: usize::MAX }, 7, 1,
            |_, _| panic!("the pool gate must not start"), &mut |_| {}).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t, &original), snapshot(&expected_store, &original));
    }
}
