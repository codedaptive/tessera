mod integration {
    use super::super::parallel_chunks::ChunkOut;
    use super::super::parallel_test_support::{pending, project, snapshot};
    use super::super::persist_batch::persist_batch;
    use super::super::persist_resolved::persist_resolved;
    use super::super::StoreResolution;
    use crate::driver::ReferenceResolver;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::shared::{EdgeKind, ReferenceKind};

    #[test]
    fn zit_persist_resolved_writes_same_rows_as_persist_batch() {
        let expected_store = project("persist-expected");
        let batch = pending(&expected_store);
        let expected_ctx = StoreContext::new(&expected_store.store, expected_store.root());
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&expected_ctx).with_imports(&imports);
        let mut expected = StoreResolution::default();
        persist_batch(&expected_store.store, &expected_ctx, &resolver, &batch, &mut expected, &mut |_| {}).unwrap();

        let t = project("persist-resolved");
        let ctx = StoreContext::new(&t.store, t.root());
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        let result = resolver.resolve_all(&batch);
        let resolved = ChunkOut { edges: resolver.create_edges(&result.resolved), type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved), resolved: result.resolved, unresolved: result.unresolved, stats: result.stats };
        let mut actual = StoreResolution::default();
        persist_resolved(&t.store, &batch, resolved, &mut actual).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t, &batch), snapshot(&expected_store, &batch));
    }

    #[test]
    fn zit_persist_resolved_returns_written_supertype_source_ids() {
        let t = project("persist-forget");
        let batch = pending(&t);
        let ctx = StoreContext::new(&t.store, t.root());
        let resolver = ReferenceResolver::new(&ctx);
        let result = resolver.resolve_all(&batch);
        let edges = resolver.create_edges(&result.resolved);
        let base = t.store.nodes_by_name("Base").unwrap().into_iter().next().unwrap().id;
        assert!(edges.iter().any(|e| e.source == base && matches!(e.kind, EdgeKind::Extends | EdgeKind::Implements)), "fixture must write Base's supertype edge");
        let resolved = ChunkOut { type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved), edges, resolved: result.resolved, unresolved: result.unresolved, stats: result.stats };
        let ids = persist_resolved(&t.store, &batch, resolved, &mut StoreResolution::default()).unwrap();
        assert!(ids.contains(&base), "missing invalidation for Base");
    }

    #[test]
    fn zit_persist_batch_returns_deleted_supertype_source_ids() {
        let t = project("batch-forget");
        let batch = pending(&t);
        let ctx = StoreContext::new(&t.store, t.root());
        let resolver = ReferenceResolver::new(&ctx);
        let result = resolver.resolve_all(&batch);
        let base = t.store.nodes_by_name("Base").unwrap().into_iter().next().unwrap().id;
        assert!(result.resolved.iter().any(|r| r.original.from_node_id == base && matches!(r.original.reference_kind, ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements))), "fixture must resolve Base's supertype reference");
        let ids = persist_batch(&t.store, &ctx, &resolver, &batch, &mut StoreResolution::default(), &mut |_| {}).unwrap();
        assert!(ids.contains(&base), "missing invalidation for Base");
    }
}
