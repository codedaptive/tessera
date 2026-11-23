use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{fixture, memory_worker, output, reference};
use super::worker_inbox::WorkerInbox;
use std::sync::mpsc;

mod integration {
    use super::super::{ChunkOut, ResolverPool};
    use super::*;
    use crate::driver::ReferenceResolver;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::test_support::context_of;
    use ::shared::Language;

    #[test]
    fn zit_finish_delivers_ticks_already_sent_before_it_starts() {
        std::thread::scope(|scope| {
            let (sent, received) = mpsc::channel();
            let body = move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, refs } = msg {
                        out.send(FromWorker::Tick {
                            worker,
                            batch,
                            resolved: 1,
                        })
                        .unwrap();
                        out.send(FromWorker::Tick {
                            worker,
                            batch,
                            resolved: 2,
                        })
                        .unwrap();
                        out.send(FromWorker::Done {
                            batch,
                            index,
                            out: output(&refs),
                        })
                        .unwrap();
                        sent.send(()).unwrap();
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let refs = vec![reference("one"), reference("two"), reference("three")];
            let batch = pool.begin_batch(vec![refs.clone()]).unwrap();
            received.recv().unwrap();
            let mut ticks = Vec::new();
            let result = pool.finish_batch(batch, &mut |n| ticks.push(n)).unwrap();
            assert_eq!(result, output(&refs));
            assert_eq!(ticks, [1, 3]);
        });
    }

    #[test]
    fn zit_finish_reports_worker_failure_and_poisons_later_begin() {
        std::thread::scope(|scope| {
            let body = |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, .. } = msg {
                        out.send(FromWorker::Failed {
                            worker,
                            batch,
                            index,
                            reason: "broken".into(),
                        })
                        .unwrap();
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let batch = pool.begin_batch(vec![vec![reference("failure")]]).unwrap();
            assert!(pool.finish_batch(batch, &mut |_| {}).is_err());
            assert!(pool.begin_batch(vec![vec![reference("later")]]).is_err());
        });
    }

    #[test]
    fn zit_begin_finish_matches_sequential_for_file_aligned_splits() {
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
                    let batch = pool.begin_batch(chunks).unwrap();
                    let mut ticks = Vec::new();
                    let actual = pool.finish_batch(batch, &mut |n| ticks.push(n)).unwrap();
                    assert_eq!(actual, expected);
                    assert_eq!(ticks.last(), Some(&ordered.len()));
                    assert!(ticks.windows(2).all(|pair| pair[0] < pair[1]));
                });
            }
        }
    }
}
