use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{output, reference};
use std::sync::mpsc;

mod integration {
    use super::*;
    use super::super::pool_test_support::{db, non_prerequisites, write_file};
    use super::super::{ChunkOut, ResolverPool};
    use crate::driver::ReferenceResolver;
    use ::resolve_base::context::ResolutionContext;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::shared::{Edge, EdgeKind, Language};
    use ::store::StoreBatch;

    #[test]
    fn zit_forget_is_delivered_to_each_worker_before_its_next_chunk() {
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
            assert_eq!(out.unresolved.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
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
            let expected = ChunkOut { edges: resolver.create_edges(&result.resolved), type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved), resolved: result.resolved, unresolved: result.unresolved, stats: result.stats };
            assert_ne!(before, expected, "fixture must exercise the changed supertype answer");
            assert_eq!(fresh, expected);
        });
    }
}
