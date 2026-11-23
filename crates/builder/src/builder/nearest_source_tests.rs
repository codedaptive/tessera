mod integration {
    #[test]
    fn zit_a_path_outside_any_git_worktree_has_no_source() {
        use super::super::builder_test_support::idle_shared;
        use super::super::nearest_source::nearest_source;
        use ::repo_state::git::temp_dir;

        let dir = temp_dir("nearest-source-no-worktree");
        let shared = idle_shared("nearest-source-no-worktree").0;
        assert_eq!(nearest_source(&shared, &dir), None);
    }
}
