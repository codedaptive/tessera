// `ServedHookEngine` is the host lock's and the server table's index calls, so its tests run them for real on indexes
// in temp folders (rit_).
mod integration {
    use super::super::hook_engine::HookEngine;
    use super::super::served_hook_engine::ServedHookEngine;
    use index::{build_project_index, IndexOptions};
    use server_core::projects::OpenProjects;
    use shared::test_support::TempDir;
    use std::sync::Arc;
    use std::time::Duration;
    use store::location::database_path;
    use tool_support::project::open_indexed_project;

    fn indexed(tag: &str) -> TempDir {
        let tmp = TempDir::new(tag);
        std::fs::write(tmp.join("orders.ts"), "export class OrderStateMachine {}\n").unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(&tmp.path, &database_path(&tmp.path), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        tmp
    }

    fn table() -> OpenProjects {
        OpenProjects::new(Arc::new(open_indexed_project), None)
    }

    #[test]
    fn rit_open_of_an_unindexed_folder_is_none() {
        let tmp = TempDir::new("hook-engine-unindexed");
        let projects = table();
        assert!(ServedHookEngine { projects: &projects }.open(&tmp.path).is_none());
    }

    #[test]
    fn rit_open_of_an_indexed_folder_is_some() {
        let tmp = indexed("hook-engine-indexed");
        let projects = table();
        let index = ServedHookEngine { projects: &projects }.open(&tmp.path).expect("the indexed project opens");
        index.close();
    }

    #[test]
    fn rit_an_idle_index_has_no_rebuild_in_progress() {
        let tmp = indexed("hook-engine-idle");
        let projects = table();
        assert!(!ServedHookEngine { projects: &projects }.rebuild_in_progress(&tmp.path));
    }
}
