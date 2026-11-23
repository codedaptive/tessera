use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{fixture, memory_worker, output, reference};
use super::worker_inbox::WorkerInbox;
use super::ChunkOut;
use crate::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::context_of;
use ::shared::Language;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};

mod integration {
    use super::super::ResolverPool;
    use super::*;

    #[test]
    fn zit_out_of_order_chunks_merge_in_index_order_and_ticks_are_cumulative() {
        std::thread::scope(|scope| {
            let (release, wait) = mpsc::channel::<()>();
            let wait = Arc::new(Mutex::new(wait));
            let body = move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, refs } = msg {
                        if index == 0 {
                            wait.lock().unwrap().recv().unwrap();
                        }
                        out.send(FromWorker::Tick {
                            worker,
                            batch,
                            resolved: refs.len(),
                        })
                        .unwrap();
                        out.send(FromWorker::Done {
                            batch,
                            index,
                            out: output(&refs),
                        })
                        .unwrap();
                        if index == 1 {
                            release.send(()).unwrap();
                        }
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let mut ticks = Vec::new();
            let result = pool
                .resolve_batch(
                    vec![
                        vec![reference("first")],
                        vec![reference("second"), reference("third")],
                    ],
                    &mut |n| ticks.push(n),
                )
                .unwrap();
            assert_eq!(
                result
                    .unresolved
                    .iter()
                    .map(|r| r.reference_name.as_str())
                    .collect::<Vec<_>>(),
                ["first", "second", "third"]
            );
            assert_eq!(result.stats.total, 3);
            assert_eq!(result.stats.unresolved, 3);
            assert_eq!(result.stats.by_method.get("fake"), Some(&3));
            assert_eq!(ticks, [2, 3]);
            let mut empty_ticks = Vec::new();
            assert_eq!(
                pool.resolve_batch(vec![], &mut |n| empty_ticks.push(n))
                    .unwrap(),
                ChunkOut::default()
            );
            assert!(empty_ticks.is_empty());
        });
    }

    #[test]
    fn zit_failed_chunk_poisoning_is_permanent_and_suppresses_forget() {
        std::thread::scope(|scope| {
            let forgotten = Arc::new(AtomicUsize::new(0));
            let body = {
                let forgotten = forgotten.clone();
                move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                    out.send(FromWorker::Ready { worker }).unwrap();
                    while let Ok(msg) = inbox.recv() {
                        match msg {
                            ToWorker::Chunk { batch, index, .. } => {
                                let _ = out.send(FromWorker::Failed {
                                    worker,
                                    batch,
                                    index,
                                    reason: "broken".into(),
                                });
                            }
                            ToWorker::ForgetSupertypes(_) => {
                                forgotten.fetch_add(1, Ordering::SeqCst);
                            }
                        }
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            assert!(pool
                .resolve_batch(vec![vec![reference("x")]], &mut |_| {})
                .is_err());
            pool.forget_supertypes(&["type".into()]);
            assert!(pool.resolve_batch(vec![], &mut |_| {}).is_err());
            drop(pool);
            assert_eq!(forgotten.load(Ordering::SeqCst), 0);
        });
    }

    #[test]
    fn zit_panicked_worker_is_reported_as_failure() {
        std::thread::scope(|scope| {
            let body = |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                if matches!(inbox.recv(), Ok(ToWorker::Chunk { .. })) {
                    panic!("worker panic");
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            assert!(pool
                .resolve_batch(vec![vec![reference("x")]], &mut |_| {})
                .is_err());
            drop(pool);
        });
    }

    #[test]
    fn zit_chunk_deduplicates_type_member_edges_across_tick_slices() {
        let (nodes, refs) = fixture(
            "A.swift",
            "struct Tool {}\nfunc caller() { Tool.missing() }\n",
            Language::Swift,
        );
        let call = refs
            .into_iter()
            .find(|r| r.reference_name == "Tool.missing")
            .unwrap();
        let refs = vec![call; 130];
        let ctx = context_of(nodes.clone());
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        let result = resolver.resolve_all(&refs);
        let expected = ChunkOut {
            edges: resolver.create_edges(&result.resolved),
            type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved),
            resolved: result.resolved,
            unresolved: result.unresolved,
            stats: result.stats,
        };
        assert_eq!(expected.type_member_edges.len(), 1);
        std::thread::scope(|scope| {
            let pool = ResolverPool::start_with(scope, 2, memory_worker(nodes)).unwrap();
            let mut ticks = Vec::new();
            let actual = pool
                .resolve_batch(vec![refs], &mut |n| ticks.push(n))
                .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(ticks, [64, 128, 130]);
        });
    }

    #[test]
    fn zit_parallel_matches_sequential_for_split_swift_file() {
        let (nodes, refs) = fixture("A.swift", "struct MyTool: ParsableCommand {}\nfunc caller() {\n MyTool.main()\n MyTool.main()\n MyTool.main()\n MyTool.main()\n MyTool.main()\n}\n", Language::Swift);
        let mut refs: Vec<_> = refs
            .into_iter()
            .filter(|r| r.reference_name == "MyTool.main")
            .collect();
        assert_eq!(refs.len(), 5);
        refs.insert(1, refs[0].clone());
        let ctx = context_of(nodes.clone());
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        let result = resolver.resolve_all(&refs);
        let expected = ChunkOut {
            edges: resolver.create_edges(&result.resolved),
            type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved),
            resolved: result.resolved,
            unresolved: result.unresolved,
            stats: result.stats,
        };
        assert_eq!(expected.type_member_edges.len(), 5);
        std::thread::scope(|scope| {
            let pool = ResolverPool::start_with(scope, 2, memory_worker(nodes)).unwrap();
            let chunks = refs.chunks(2).map(|chunk| chunk.to_vec()).collect();
            let actual = pool.resolve_batch(chunks, &mut |_| {}).unwrap();
            assert_eq!(actual, expected);
        });
    }

    #[test]
    fn zit_parallel_matches_sequential_for_file_aligned_splits() {
        let (mut nodes, mut refs) = fixture(
            "A.swift",
            "struct Tool {}\nfunc swiftCaller() { Tool.missing() }\n",
            Language::Swift,
        );
        let (rust_nodes, rust_refs) = fixture(
            "B.rs",
            "fn alpha() {}\nfn beta() {}\nfn caller() { alpha(); beta(); }\n",
            Language::Rust,
        );
        nodes.extend(rust_nodes);
        refs.extend(rust_refs);
        let swift: Vec<_> = refs
            .iter()
            .filter(|r| r.file_path.as_deref() == Some("A.swift"))
            .cloned()
            .collect();
        let rust: Vec<_> = refs
            .iter()
            .filter(|r| r.file_path.as_deref() == Some("B.rs"))
            .cloned()
            .collect();
        assert!(!swift.is_empty());
        assert!(rust.len() >= 2);
        let ordered: Vec<_> = swift.iter().chain(&rust).cloned().collect();
        let ctx = context_of(nodes.clone());
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        let result = resolver.resolve_all(&ordered);
        let expected = ChunkOut {
            edges: resolver.create_edges(&result.resolved),
            type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved),
            resolved: result.resolved,
            unresolved: result.unresolved,
            stats: result.stats,
        };
        for workers in [2, 4] {
            for split in [true, false] {
                std::thread::scope(|scope| {
                    let pool =
                        ResolverPool::start_with(scope, workers, memory_worker(nodes.clone()))
                            .unwrap();
                    let chunks = if split {
                        vec![swift.clone(), rust.clone()]
                    } else {
                        vec![ordered.clone()]
                    };
                    let mut ticks = Vec::new();
                    let actual = pool.resolve_batch(chunks, &mut |n| ticks.push(n)).unwrap();
                    assert_eq!(actual, expected);
                    assert_eq!(ticks.last(), Some(&ordered.len()));
                    assert!(ticks.windows(2).all(|pair| pair[0] < pair[1]));
                });
            }
        }
    }
}
