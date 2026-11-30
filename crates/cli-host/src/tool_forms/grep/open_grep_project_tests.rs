mod integration {
    use super::super::open_grep_project::open_grep_project;
    use server_core::projects::ProjectHandle;
    use shared::{test_support::TempDir, PROGRAM_NAME};
    use tool_support::project::test_project::TestProject;

    #[test]
    fn rit_nested_cwd_finds_ancestor_index() {
        let p = TestProject::with_rows("open-grep-parent", &[], &[], &[], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        assert_eq!(open_grep_project(None, &p.root().join("src")).unwrap().root(), p.root());
    }

    #[test]
    fn rit_explicit_path_resolves_from_cwd_without_ancestor_walk() {
        let p = TestProject::with_rows("open-grep-explicit", &[], &[], &[], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        assert_eq!(open_grep_project(Some(".."), &p.root().join("src")).unwrap().root(), p.root());
        assert_eq!(open_grep_project(Some("src"), p.root()).err().unwrap(), format!("✗ no codegraph index at {} — run {PROGRAM_NAME} init there first", p.root().join("src").display()));
    }

    #[test]
    fn rit_no_ancestor_index_reports_cwd() {
        let p = TempDir::new("open-grep-missing");
        assert_eq!(open_grep_project(None, &p.path).err().unwrap(), format!("✗ no codegraph index at or above {} — run {PROGRAM_NAME} init in the project first", p.path.display()));
    }

    #[test]
    fn rit_explicit_unindexed_path_reports_root() {
        let p = TempDir::new("open-grep-no-root");
        assert_eq!(open_grep_project(Some("."), &p.path).err().unwrap(), format!("✗ no codegraph index at {} — run {PROGRAM_NAME} init there first", p.path.display()));
    }
}
