use super::pool_message::{FromWorker, ToWorker};
use super::{ChunkOut, ResolverPool};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, UnresolvedReference};
use std::sync::{Arc, Mutex, mpsc};
use std::sync::atomic::{AtomicUsize, Ordering};

fn reference(name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(), reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(), line: 1, column: 1,
        file_path: Some("a.rs".into()), language: Some(Language::Rust),
        candidates: None, row_id: None,
    }
}

fn output(refs: &[UnresolvedReference]) -> ChunkOut {
    let mut out = ChunkOut::default();
    out.result.unresolved = refs.iter().map(|r| UnresolvedRef {
        from_node_id: r.from_node_id.clone(), reference_name: r.reference_name.clone(),
        reference_kind: r.reference_kind, line: r.line, column: r.column,
        file_path: "a.rs".into(), language: Language::Rust, candidates: None,
        row_id: None, name_tail: None,
    }).collect();
    out.result.stats.total = refs.len();
    out.result.stats.unresolved = refs.len();
    out.result.stats.by_method.insert("fake".into(), refs.len());
    out
}

#[test]
fn start_rejects_small_pools_caps_workers_and_drop_joins() {
    std::thread::scope(|scope| {
        let exits = Arc::new(AtomicUsize::new(0));
        let body = { let exits = exits.clone(); move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
            out.send(FromWorker::Ready { worker }).unwrap();
            while inbox.recv().is_ok() {}
            exits.fetch_add(1, Ordering::SeqCst);
        }};
        assert!(ResolverPool::start_with(scope, 0, body.clone()).is_none());
        assert!(ResolverPool::start_with(scope, 1, body.clone()).is_none());
        let pool = ResolverPool::start_with(scope, 9, body).unwrap();
        assert_eq!(pool.workers(), 4);
        drop(pool);
        assert_eq!(exits.load(Ordering::SeqCst), 4);
    });
}

#[test]
fn failed_open_joins_every_spawned_worker_before_returning_none() {
    std::thread::scope(|scope| {
        let exits = Arc::new(AtomicUsize::new(0));
        let body = { let exits = exits.clone(); move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
            if worker == 0 {
                out.send(FromWorker::OpenFailed { worker, reason: "cannot open".into() }).unwrap();
            } else {
                let _ = out.send(FromWorker::Ready { worker });
                while inbox.recv().is_ok() {}
            }
            exits.fetch_add(1, Ordering::SeqCst);
        }};
        assert!(ResolverPool::start_with(scope, 4, body).is_none());
        assert_eq!(exits.load(Ordering::SeqCst), 4);
    });
}

#[test]
fn out_of_order_chunks_merge_in_index_order_and_ticks_are_cumulative() {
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
        assert_eq!(result.result.unresolved.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["first", "second", "third"]);
        assert_eq!(result.result.stats.total, 3);
        assert_eq!(result.result.stats.unresolved, 3);
        assert_eq!(result.result.stats.by_method.get("fake"), Some(&3));
        assert_eq!(ticks, [2, 3]);
        let mut empty_ticks = Vec::new();
        assert_eq!(pool.resolve_batch(vec![], &mut |n| empty_ticks.push(n)).unwrap(), ChunkOut::default());
        assert!(empty_ticks.is_empty());
    });
}

#[test]
fn failed_chunk_poisoning_is_permanent_and_suppresses_forget() {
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
fn forget_is_delivered_to_each_worker_before_its_next_chunk() {
    std::thread::scope(|scope| {
        let body = move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
            out.send(FromWorker::Ready { worker }).unwrap();
            let mut forgot = false;
            while let Ok(msg) = inbox.recv() {
                match msg {
                    ToWorker::ForgetSupertypes(ids) => forgot = ids == ["type"],
                    ToWorker::Chunk { index, refs } => {
                        if !forgot { let _ = out.send(FromWorker::Failed { worker, index, reason: "not forgotten".into() }); continue; }
                        out.send(FromWorker::Tick { worker, resolved: refs.len() }).unwrap();
                        out.send(FromWorker::Done { worker, index, out: output(&refs) }).unwrap();
                    }
                }
            }
        };
        let pool = ResolverPool::start_with(scope, 2, body).unwrap();
        pool.forget_supertypes(&["type".into()]);
        let out = pool.resolve_batch(vec![vec![reference("a")], vec![reference("b")]], &mut |_| {}).unwrap();
        assert_eq!(out.result.unresolved.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    });
}

#[cfg(test)]
mod integration {
    use super::*;
    use crate::driver::ReferenceResolver;
    use ::extract::extract_file;
    use ::resolve_base::context::ResolutionContext;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::shared::{Edge, FileRecord, ReferenceKind};
    use ::store::StoreBatch;
    use std::path::PathBuf;

    fn db(t: &TempStore) -> PathBuf {
        t.root().parent().unwrap().join("index/tessera.db")
    }

    fn write_file(t: &TempStore, path: &str, content: &str, language: Language) {
        t.write(path, content);
        let mut found = extract_file(path, content, language).unwrap();
        for r in &mut found.unresolved_references {
            r.file_path = Some(path.into());
            r.language = Some(language);
        }
        let file = FileRecord {
            path: path.into(), content_hash: "h".into(), language,
            size: content.len() as u64, modified_at: 0, indexed_at: 0,
            node_count: found.nodes.len() as u32, errors: None, generated: None,
        };
        t.store.write_batch(&StoreBatch {
            nodes: &found.nodes, edges: &found.edges,
            references: &found.unresolved_references, files: &[file],
        }).unwrap();
    }

    fn non_prerequisites(t: &TempStore) -> Vec<UnresolvedReference> {
        t.store.pending_references_after(0, 1000, None).unwrap().into_iter()
            .filter(|r| !matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)))
            .collect()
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
            result,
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

    #[test]
    fn zit_chunk_deduplicates_type_member_edges_across_tick_slices() {
        let t = TempStore::new("pool-dedup");
        write_file(&t, "A.swift", "struct Tool {}\nfunc caller() { Tool.missing() }\n", Language::Swift);
        let call = non_prerequisites(&t).into_iter().find(|r| r.reference_name == "Tool.missing").unwrap();
        let refs = vec![call; 130];
        let root = t.root();
        let ctx = StoreContext::new(&t.store, &root);
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        let result = resolver.resolve_all(&refs);
        let expected = ChunkOut { edges: resolver.create_edges(&result.resolved), type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved), result };
        assert_eq!(expected.type_member_edges.len(), 1);
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, &db(&t), &root, 2).unwrap();
            let mut ticks = Vec::new();
            let actual = pool.resolve_batch(vec![refs], &mut |n| ticks.push(n)).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(ticks, [64, 128, 130]);
        });
    }

    #[test]
    fn zit_missing_database_refuses_to_start() {
        let t = TempStore::new("pool-missing");
        std::thread::scope(|scope| {
            assert!(ResolverPool::start(scope, &t.root().join("missing.db"), &t.root(), 2).is_none());
        });
    }

    #[test]
    fn zit_forget_supertypes_refreshes_the_worker_answer() {
        let t = TempStore::new("pool-forget");
        write_file(&t, "A.swift", "class Parent { static func go() {} }\nclass Child: Parent {}\nfunc caller() { Child.go() }\n", Language::Swift);
        let root = t.root();
        let ctx = StoreContext::new(&t.store, &root);
        let child = ctx.get_nodes_by_name("Child")[0].id.clone();
        let parent = ctx.get_nodes_by_name("Parent")[0].id.clone();
        let call = non_prerequisites(&t).into_iter().find(|r| r.reference_name == "Child.go").unwrap();
        std::thread::scope(|scope| {
            let pool = ResolverPool::start(scope, &db(&t), &root, 2).unwrap();
            let batch = || vec![vec![call.clone()]];
            let before = pool.resolve_batch(batch(), &mut |_| {}).unwrap();
            let edge = Edge { source: child.clone(), target: parent.clone(), kind: EdgeKind::Extends, metadata: None, line: None, column: None, provenance: None };
            t.store.write_batch(&StoreBatch { edges: &[edge], ..StoreBatch::default() }).unwrap();
            let stale = pool.resolve_batch(batch(), &mut |_| {}).unwrap();
            assert_eq!(stale, before);
            pool.forget_supertypes(&[child.clone()]);
            let fresh = pool.resolve_batch(batch(), &mut |_| {}).unwrap();
            let fresh_ctx = StoreContext::new(&t.store, &root);
            let imports = JsImportResolver::new();
            let resolver = ReferenceResolver::new(&fresh_ctx).with_imports(&imports);
            let result = resolver.resolve_all(&[call.clone()]);
            let expected = ChunkOut { edges: resolver.create_edges(&result.resolved), type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved), result };
            assert_ne!(before, expected, "fixture must exercise the changed supertype answer");
            assert_eq!(fresh, expected);
        });
    }
}

#[test]
fn panicked_worker_is_reported_as_failure() {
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
