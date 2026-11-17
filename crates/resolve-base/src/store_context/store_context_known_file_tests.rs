//! `StoreContext::known_file` over a real store: the indexed-files answer of the fork's `fileExists`
//! (src/resolution/index.ts:1017-1019).

mod integration {
    use super::super::MemoBounds;
    use super::super::StoreContext;
    use crate::context::ResolutionContext;
    use crate::test_support::TempStore;
    use ::shared::FileRecord;
    use ::shared::Language;
    use ::store::StoreBatch;

    /// A store whose only indexed file is `src/a.ts`; nothing is written to disk.
    fn indexed_a() -> TempStore {
        let t = TempStore::new("known-file");
        let record = FileRecord {
            path: "src/a.ts".into(),
            content_hash: "h".into(),
            language: Language::Typescript,
            size: 1,
            modified_at: 0,
            indexed_at: 0,
            node_count: 0,
            errors: None,
            generated: None,
        };
        t.store
            .write_batch(&StoreBatch {
                files: &[record],
                ..StoreBatch::default()
            })
            .expect("write");
        t
    }

    fn file_exists_hits(ctx: &StoreContext<'_>) -> u64 {
        ctx.profile().methods.get("file_exists").map_or(0, |c| c.memo_hits)
    }

    #[test]
    fn zit_known_file_answers_from_a_held_list_without_a_memo_hit() {
        let t = indexed_a();
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.get_all_files(), ["src/a.ts"]);
        assert_eq!(ctx.known_file("src/a.ts"), Some(true));
        assert_eq!(ctx.known_file("src/b.ts"), Some(false));
        assert_eq!(file_exists_hits(&ctx), 0);
    }

    #[test]
    fn zit_known_file_reads_the_list_once_when_not_held() {
        let t = indexed_a();
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.known_file("src/a.ts"), Some(true));
        assert_eq!(ctx.known_file("src/b.ts"), Some(false));
        assert_eq!(ctx.profile().reads["all_files"].calls, 1);
        assert_eq!(file_exists_hits(&ctx), 0);
    }

    #[test]
    fn zit_known_file_is_none_with_the_memos_off() {
        let t = indexed_a();
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        assert_eq!(ctx.known_file("src/a.ts"), None);
    }
}
