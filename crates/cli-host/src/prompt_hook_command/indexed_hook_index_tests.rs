// `IndexedHookIndex` is the tools lane's symbol lookup and explore over the store, so its tests run them for real
// on an index in a temp folder (S-155: rit_).
mod integration {
    use super::super::hook_index::HookIndex;
    use super::super::indexed_hook_index::IndexedHookIndex;
    use index::{build_project_index, IndexOptions};
    use shared::test_repo::{add_worktree, init_repo};
    use shared::test_support::TempDir;
    use std::path::Path;
    use std::time::Duration;
    use store::location::database_path;
    use tool_support::project::IndexedProject;

    /// The fork's hook fixture (`frontload-hook.test.ts` :421): `submitOrder` reaches `transition`.
    const ORDERS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return this.transition('submitted'); }\n  transition(state: string) { return state.length > 0; }\n}\n";

    fn opened(root: &Path) -> IndexedHookIndex {
        std::fs::write(root.join("orders.ts"), ORDERS).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        IndexedHookIndex { project: IndexedProject::open(root).unwrap() }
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
             may reflect another branch, and symbols changed only here are missing. Run \"tessera init -i\" here for a \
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
