// `IndexedHookIndex` is the tools lane's symbol lookup and explore over the store, so its tests run them for real
// on an index in a temp folder (S-155: rit_).
mod integration {
    use super::super::hook_index::HookIndex;
    use super::super::indexed_hook_index::IndexedHookIndex;
    use index::{build_project_index, IndexOptions};
    use shared::test_support::TempDir;
    use std::time::Duration;
    use store::location::database_path;
    use tool_support::project::IndexedProject;

    /// The fork's hook fixture (`frontload-hook.test.ts` :418): `submitOrder` reaches `transition`.
    const ORDERS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return this.transition('submitted'); }\n  transition(state: string) { return state.length > 0; }\n}\n";

    fn opened(tmp: &TempDir) -> IndexedHookIndex {
        std::fs::write(tmp.join("orders.ts"), ORDERS).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(&tmp.path, &database_path(&tmp.path), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        IndexedHookIndex { project: IndexedProject::open(&tmp.path).unwrap() }
    }

    #[test]
    fn rit_has_symbol_is_true_for_an_indexed_name_and_false_for_another() {
        let tmp = TempDir::new("hook-index-symbol");
        let index = Box::new(opened(&tmp));
        assert!(index.has_symbol("OrderStateMachine"));
        assert!(index.has_symbol("submitOrder"));
        assert!(!index.has_symbol("MissingService"));
        index.close();
    }

    #[test]
    fn rit_explore_answers_the_query_without_error() {
        let tmp = TempDir::new("hook-index-explore");
        let index = Box::new(opened(&tmp));
        let answer = index.explore("how does submitOrder reach transition?", &tmp.path);
        assert!(!answer.is_error, "{}", answer.text);
        assert!(answer.text.contains("**Exploration: how does submitOrder reach transition?**"), "{}", answer.text);
        assert!(answer.text.contains("transition"), "{}", answer.text);
        index.close();
    }
}
