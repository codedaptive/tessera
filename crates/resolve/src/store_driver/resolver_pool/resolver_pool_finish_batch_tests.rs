use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{output, reference};
use std::sync::mpsc;

mod integration {
    use super::*;
    use super::super::pool_test_support::{db, non_prerequisites, write_file};
    use super::super::{ChunkOut, ResolverPool};
    use crate::driver::ReferenceResolver;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::shared::Language;

    #[test]
    fn zit_finish_delivers_ticks_already_sent_before_it_starts() {
        std::thread::scope(|scope| {
            let (sent, received) = mpsc::channel();
            let body = move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { index, refs } = msg {
                        out.send(FromWorker::Tick { worker, resolved: 1 }).unwrap();
                        out.send(FromWorker::Tick { worker, resolved: 2 }).unwrap();
                        out.send(FromWorker::Done { worker, index, out: output(&refs) }).unwrap();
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
            let body = |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { index, .. } = msg {
                        out.send(FromWorker::Failed { worker, index, reason: "broken".into() }).unwrap();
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
        let t = TempStore::new("pool-split-batch-equivalence");
        write_file(&t, "A.swift", "struct Tool {}\nfunc swiftCaller() { Tool.missing() }\n", Language::Swift);
        write_file(&t, "B.rs", "fn alpha() {}\nfn beta() {}\nfn caller() { alpha(); beta(); }\n", Language::Rust);
        let refs = non_prerequisites(&t);
        let swift: Vec<_> = refs.iter().filter(|r| r.file_path.as_deref() == Some("A.swift")).cloned().collect();
        let rust: Vec<_> = refs.iter().filter(|r| r.file_path.as_deref() == Some("B.rs")).cloned().collect();
        assert!(!swift.is_empty());
        assert!(rust.len() >= 2);
        let ordered: Vec<_> = swift.iter().chain(&rust).cloned().collect();
        let root = t.root();
        let ctx = StoreContext::new(&t.store, &root);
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
                    let pool = ResolverPool::start(scope, &db(&t), &root, workers).unwrap();
                    let chunks = if split { vec![swift.clone(), rust.clone()] } else { vec![ordered.clone()] };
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
