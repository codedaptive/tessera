mod integration {
    use super::super::builder_test_support::idle_shared;
    use super::super::seed_worktree::seed_worktree;
    use super::super::{FenceKind, SeedOutcome, REBUILD_IN_PROGRESS_MESSAGE};
    use ::repo_state::git::temp_dir;
    use ::store::location::database_path;
    use ::store::Store;

    fn canonical(path: &std::path::Path) -> String {
        std::fs::canonicalize(path).unwrap().to_string_lossy().into_owned()
    }

    #[test]
    fn zit_a_path_that_is_not_a_folder_has_no_sibling_and_queues_nothing() {
        let dir = temp_dir("seed-worktree-not-a-folder");
        let file = dir.join("file.rs");
        std::fs::write(&file, "fn f() {}\n").unwrap();
        let missing = dir.join("missing");
        let shared = idle_shared("seed-worktree-not-a-folder").0;
        for path in [&file, &missing] {
            assert_eq!(seed_worktree(&shared, path), SeedOutcome::NoSibling, "{}", path.display());
            let state = shared.lock();
            let queue = state.queue.state();
            assert!(queue.waiting.is_empty());
            assert!(queue.running.is_none());
            assert!(state.building.is_empty());
        }
    }

    fn index(dir: &std::path::Path) {
        let store = Store::open_writer(&database_path(dir)).unwrap();
        store.set_metadata("fixture", "value", 1).unwrap();
        store.close().unwrap();
    }

    #[test]
    fn zit_an_indexed_folder_outside_git_is_already_indexed() {
        let dir = temp_dir("seed-worktree-indexed");
        index(&dir);
        let shared = idle_shared("seed-worktree-indexed").0;
        assert_eq!(seed_worktree(&shared, &dir), SeedOutcome::AlreadyIndexed { root: canonical(&dir) });
        assert!(shared.lock().queue.state().waiting.is_empty());
    }

    #[test]
    fn zit_an_indexed_folder_a_rebuild_holds_fails_with_the_rebuild_message() {
        let dir = temp_dir("seed-worktree-fenced");
        index(&dir);
        let path = canonical(&dir);
        let shared = idle_shared("seed-worktree-fenced").0;
        shared.lock().fences.fence(&path, FenceKind::Index, None).unwrap();
        let outcome = seed_worktree(&shared, &dir);
        shared.lock().fences.release_all();
        assert_eq!(outcome, SeedOutcome::Failed { message: REBUILD_IN_PROGRESS_MESSAGE.into() });
    }

    #[test]
    fn zit_a_folder_outside_git_without_an_index_has_no_sibling_and_queues_nothing() {
        let dir = temp_dir("seed-worktree-no-sibling");
        let shared = idle_shared("seed-worktree-no-sibling").0;
        assert_eq!(seed_worktree(&shared, &dir), SeedOutcome::NoSibling);
        let state = shared.lock();
        let queue = state.queue.state();
        assert!(queue.waiting.is_empty());
        assert!(queue.running.is_none());
        assert!(state.building.is_empty());
    }
}
