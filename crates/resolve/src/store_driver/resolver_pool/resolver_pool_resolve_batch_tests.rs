use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{output, reference};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};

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
    fn zit_out_of_order_chunks_merge_in_index_order_and_ticks_are_cumulative() {
        std::thread::scope(|scope| {
            let (release, wait) = mpsc::channel::<()>();
            let wait = Arc::new(Mutex::new(wait));
            let body = move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { index, refs } = msg {
                        if index == 0 { wait.lock().unwrap().recv().unwrap(); }
                        out.send(FromWorker::Tick { worker, resolved: refs.len() }).unwrap();
                        out.send(FromWorker::Done { worker, index, out: output(&refs) }).unwrap();
                        if index == 1 { release.send(()).unwrap(); }
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let mut ticks = Vec::new();
            let result = pool.resolve_batch(vec![vec![reference("first")], vec![reference("second"), reference("third")]], &mut |n| ticks.push(n)).unwrap();
            assert_eq!(result.unresolved.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["first", "second", "third"]);
            assert_eq!(result.stats.total, 3);
            assert_eq!(result.stats.unresolved, 3);
            assert_eq!(result.stats.by_method.get("fake"), Some(&3));
            assert_eq!(ticks, [2, 3]);
            let mut empty_ticks = Vec::new();
            assert_eq!(pool.resolve_batch(vec![], &mut |n| empty_ticks.push(n)).unwrap(), ChunkOut::default());
            assert!(empty_ticks.is_empty());
        });
    }

    #[test]
    fn zit_failed_chunk_poisoning_is_permanent_and_suppresses_forget() {
        std::thread::scope(|scope| {
            let forgotten = Arc::new(AtomicUsize::new(0));
            let body = { let forgotten = forgotten.clone(); move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    match msg {
                        ToWorker::Chunk { index, .. } => { let _ = out.send(FromWorker::Failed { worker, index, reason: "broken".into() }); }
                        ToWorker::ForgetSupertypes(_) => { forgotten.fetch_add(1, Ordering::SeqCst); }
                    }
                }
            }};
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            assert!(pool.resolve_batch(vec![vec![reference("x")]], &mut |_| {}).is_err());
            pool.forget_supertypes(&["type".into()]);
            assert!(pool.resolve_batch(vec![], &mut |_| {}).is_err());
            drop(pool);
            assert_eq!(forgotten.load(Ordering::SeqCst), 0);
        });
    }

    #[test]
    fn zit_panicked_worker_is_reported_as_failure() {
        struct Exit { worker: usize, out: mpsc::Sender<FromWorker> }
        impl Drop for Exit { fn drop(&mut self) { let _ = self.out.send(FromWorker::Exited { worker: self.worker }); } }
        std::thread::scope(|scope| {
            let body = |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                let _exit = Exit { worker, out: out.clone() };
                out.send(FromWorker::Ready { worker }).unwrap();
                if matches!(inbox.recv(), Ok(ToWorker::Chunk { .. })) { panic!("worker panic"); }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            assert!(pool.resolve_batch(vec![vec![reference("x")]], &mut |_| {}).is_err());
            drop(pool);
        });
    }

    #[test]
    fn zit_parallel_matches_sequential_for_file_aligned_splits() {
        let t = TempStore::new("pool-equivalence");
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
