mod integration {
    use super::super::pool_message::{FromWorker, ToWorker};
    use super::super::pool_test_support::{db, non_prerequisites, write_file};
    use super::super::store_worker::store_worker;
    use super::super::ChunkOut;
    use crate::driver::ReferenceResolver;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::shared::Language;
    use ::store::Store;
    use std::sync::mpsc;

    #[test]
    fn rit_a_missing_database_sends_open_failed_and_nothing_else() {
        let t = TempStore::new("worker-missing");
        let missing = t.root().join("missing.db");
        let expected = Store::open_reader(&missing).err().unwrap().to_string();
        let (_send, inbox) = mpsc::channel::<ToWorker>();
        let (outbox, receive) = mpsc::channel();
        store_worker(3, &missing, &t.root(), inbox, outbox);
        assert!(matches!(receive.recv(), Ok(FromWorker::OpenFailed { worker: 3, reason }) if reason == expected));
        assert!(receive.recv().is_err(), "the worker sent nothing more and let its outbox go");
    }

    #[test]
    fn rit_a_real_store_sends_ready_then_serves_a_chunk() {
        let t = TempStore::new("worker-ready");
        write_file(&t, "B.rs", "fn alpha() {}\nfn caller() { alpha(); }\n", Language::Rust);
        let refs = non_prerequisites(&t);
        assert!(!refs.is_empty());
        let root = t.root();
        let ctx = StoreContext::new(&t.store, &root);
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        let result = resolver.resolve_all(&refs);
        let expected = ChunkOut { edges: resolver.create_edges(&result.resolved), type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved), resolved: result.resolved, unresolved: result.unresolved, stats: result.stats };
        let (send, inbox) = mpsc::channel();
        send.send(ToWorker::Chunk { batch: 2, index: 4, refs: refs.clone() }).unwrap();
        drop(send);
        let (outbox, receive) = mpsc::channel();
        store_worker(1, &db(&t), &root, inbox, outbox);
        assert!(matches!(receive.recv(), Ok(FromWorker::Ready { worker: 1 })));
        assert!(matches!(receive.recv(), Ok(FromWorker::Tick { worker: 1, batch: 2, resolved }) if resolved == refs.len()));
        assert!(matches!(receive.recv(), Ok(FromWorker::Done { worker: 1, batch: 2, index: 4, out }) if out == expected));
        assert!(receive.recv().is_err(), "the closed inbox ended the worker");
    }
}
