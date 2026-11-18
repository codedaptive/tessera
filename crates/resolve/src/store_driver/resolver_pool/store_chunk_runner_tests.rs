mod integration {
    use super::super::chunk_runner::ChunkRunner;
    use super::super::pool_test_support::{db, non_prerequisites, reference, write_file};
    use super::super::store_chunk_runner::StoreChunkRunner;
    use super::super::{ChunkOut, ResolverPool};
    use crate::driver::ReferenceResolver;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::shared::Language;
    use ::store::StoreError;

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
        let expected = ChunkOut { edges: resolver.create_edges(&result.resolved), type_member_edges: resolver.unresolved_type_member_edges(&result.unresolved), resolved: result.resolved, unresolved: result.unresolved, stats: result.stats };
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
    fn zit_a_store_error_the_context_holds_is_the_chunks_error_once() {
        let t = TempStore::new("pool-runner-error");
        let ctx = StoreContext::new(&t.store, t.root());
        let resolver = ReferenceResolver::new(&ctx);
        let runner = StoreChunkRunner { ctx: &ctx, resolver: &resolver };
        let _: Vec<String> = ctx.keep(Err(StoreError::ReadOnly));
        let mut ticks = Vec::new();
        let answer = runner.run(&[reference("alpha")], &mut |n| ticks.push(n));
        assert_eq!(answer, Err(StoreError::ReadOnly.to_string()));
        assert_eq!(ticks, [1]);
        assert!(runner.run(&[reference("alpha")], &mut |_| {}).is_ok(), "the error is taken once");
    }
}
