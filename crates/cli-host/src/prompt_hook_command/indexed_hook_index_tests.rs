// `IndexedHookIndex` is the tools lane's symbol lookup, segment matching and explore over the store, so its tests run them for real
// on an index in a temp folder (S-155: rit_).
mod integration {
    use super::super::hook_index::HookIndex;
    use super::super::indexed_hook_index::IndexedHookIndex;
    use index::{build_project_index, IndexOptions};
    use shared::test_repo::{add_worktree, init_repo};
    use shared::test_support::TempDir;
    use std::path::Path;
    #[cfg(unix)]
    use std::process::{Child, Command};
    use std::time::Duration;
    use store::location::database_path;
    use shared::{NodeKind, PROGRAM_NAME};
    use tool_support::project::{IndexedProject, SegmentMatch};

    /// The fork's hook fixture (`frontload-hook.test.ts` :421): `submitOrder` reaches `transition`.
    const ORDERS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return this.transition('submitted'); }\n  transition(state: string) { return state.length > 0; }\n}\n";

    fn built(root: &Path) {
        std::fs::write(root.join("orders.ts"), ORDERS).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
    }

    fn opened(root: &Path) -> IndexedHookIndex {
        built(root);
        IndexedHookIndex { project: IndexedProject::open(root).unwrap() }
    }

    /// An index built as `opened` builds it, its segment vocab then emptied through a writer, as an index from
    /// before the vocab table holds none.
    fn opened_with_empty_vocab(root: &Path) -> IndexedHookIndex {
        built(root);
        let writer = store::Store::open_writer(&database_path(root)).unwrap();
        writer.clear_name_segment_vocab().unwrap();
        writer.close().unwrap();
        let index = IndexedHookIndex { project: IndexedProject::open(root).unwrap() };
        assert!(vocab_empty(&index));
        index
    }

    fn vocab_empty(index: &IndexedHookIndex) -> bool {
        index.project.graph().store().is_name_segment_vocab_empty().unwrap()
    }

    #[cfg(unix)]
    /// `sleep 30`, a live process other than this one, recorded as the holder of the index's `writer.pid`; killed
    /// on drop.
    struct OtherWriter(Child);
    #[cfg(unix)]
    impl OtherWriter {
        fn holding(root: &Path) -> Self {
            let child = OtherWriter(Command::new("sleep").arg("30").spawn().unwrap());
            let record = serde_json::json!({"pid": child.0.id(), "mode": "sync", "startedAt": 1});
            std::fs::write(database_path(root).with_file_name("writer.pid"), serde_json::to_vec(&record).unwrap())
                .unwrap();
            child
        }
    }
    #[cfg(unix)]
    impl Drop for OtherWriter {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn rit_heal_fills_an_empty_vocab_under_a_free_lock() {
        let tmp = TempDir::new("hook-index-heal");
        let index = Box::new(opened_with_empty_vocab(&tmp.path));
        assert!(index.heal_segment_vocab());
        assert!(!vocab_empty(&index));
        index.close();
    }

    #[cfg(unix)]
    #[test]
    fn rit_heal_with_the_lock_held_by_another_writer_is_false_and_leaves_the_vocab_empty() {
        let tmp = TempDir::new("hook-index-heal-busy");
        let index = Box::new(opened_with_empty_vocab(&tmp.path));
        let _writer = OtherWriter::holding(&tmp.path);
        assert!(!index.heal_segment_vocab());
        assert!(vocab_empty(&index));
        index.close();
    }

    #[cfg(unix)]
    #[test]
    fn rit_heal_of_a_populated_vocab_is_true_even_with_the_lock_held_by_another_writer() {
        let tmp = TempDir::new("hook-index-heal-populated");
        let index = Box::new(opened(&tmp.path));
        assert!(!vocab_empty(&index));
        let _writer = OtherWriter::holding(&tmp.path);
        assert!(index.heal_segment_vocab());
        index.close();
    }

    #[test]
    fn rit_has_symbol_is_true_for_an_indexed_name_and_false_for_another() {
        let tmp = TempDir::new("hook-index-symbol");
        let index = Box::new(opened(&tmp.path));
        assert!(index.has_symbol("OrderStateMachine"));
        assert!(index.has_symbol("submitOrder"));
        assert!(!index.has_symbol("MissingService"));
        index.close();
    }

    #[test]
    fn rit_segment_matches_name_the_class_for_its_words_and_nothing_for_unrelated_words() {
        let tmp = TempDir::new("hook-index-segments");
        let index = Box::new(opened(&tmp.path));
        let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let matches = index.segment_matches(&words(&["state", "machine"]));
        // ORDERS opens with a blank line, so the class is declared on line 2.
        let expected =
            SegmentMatch { name: "OrderStateMachine".into(), kind: NodeKind::Class, file_path: "orders.ts".into(), start_line: 2 };
        assert!(matches.contains(&expected), "{matches:?}");
        assert_eq!(index.segment_matches(&words(&["inventory", "warehouse"])), vec![]);
        index.close();
    }

    #[test]
    fn rit_explore_answers_the_query_without_error() {
        let tmp = TempDir::new("hook-index-explore");
        let index = Box::new(opened(&tmp.path));
        let answer = index.explore("how does submitOrder reach transition?", &tmp.path);
        assert!(!answer.is_error, "{}", answer.text);
        assert!(answer.text.contains("**Exploration: how does submitOrder reach transition?**"), "{}", answer.text);
        assert!(answer.text.contains("transition"), "{}", answer.text);
        index.close();
    }

    #[test]
    fn rit_explore_from_another_worktree_starts_with_the_worktree_notice() {
        // The index lives in the main checkout; the prompt comes from a linked worktree of the same repository.
        let tmp = TempDir::new("hook-index-worktree");
        let main = init_repo(&tmp.join("main"));
        let worktree = tmp.join("linked");
        add_worktree(&main, &worktree);
        let index = Box::new(opened(&main));
        let answer = index.explore("how does submitOrder reach transition?", &worktree);
        let notice = format!(
            "⚠ CodeGraph results below come from a different git worktree ({}), not where you're working ({}) — they \
             may reflect another branch, and symbols changed only here are missing. Run \"{PROGRAM_NAME} init -i\" here for a \
             worktree-local index.\n\n",
            main.display(),
            worktree.display()
        );
        assert!(!answer.is_error, "{}", answer.text);
        assert!(answer.text.starts_with(&notice), "{}", answer.text);
        assert!(answer.text[notice.len()..].contains("**Exploration: how does submitOrder reach transition?**"), "{}", answer.text);
        index.close();
    }
}
