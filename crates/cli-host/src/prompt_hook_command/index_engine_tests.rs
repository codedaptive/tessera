// `IndexEngine` is the host lock's and the tools' index calls, so its tests run them for real on indexes in temp
// folders (S-155: rit_).
mod integration {
    use super::super::hook_engine::HookEngine;
    use super::super::index_engine::IndexEngine;
    use index::{build_project_index, IndexOptions};
    use shared::test_support::TempDir;
    use std::time::Duration;
    use store::location::database_path;

    fn indexed(tag: &str) -> TempDir {
        let tmp = TempDir::new(tag);
        std::fs::write(tmp.join("orders.ts"), "export class OrderStateMachine {}\n").unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(&tmp.path, &database_path(&tmp.path), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        tmp
    }

    #[test]
    fn rit_open_of_an_unindexed_folder_is_none() {
        let tmp = TempDir::new("hook-engine-unindexed");
        assert!(IndexEngine.open(&tmp.path).is_none());
    }

    #[test]
    fn rit_open_of_an_indexed_folder_is_some() {
        let tmp = indexed("hook-engine-indexed");
        let index = IndexEngine.open(&tmp.path).expect("the indexed project opens");
        index.close();
    }

    #[test]
    fn rit_an_idle_index_has_no_rebuild_in_progress() {
        let tmp = indexed("hook-engine-idle");
        assert!(!IndexEngine.rebuild_in_progress(&tmp.path));
    }
}
