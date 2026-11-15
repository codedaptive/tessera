mod integration {
    use super::super::open_suspects_project::open_suspects_project;
    use server_core::projects::ProjectHandle;
    use shared::test_support::TempDir;
    use tool_support::project::test_project::TestProject;

    #[test]
    fn rit_cwd_subdirectory_opens_ancestor_index() {
        let p = TestProject::with_rows("open-suspects-parent", &[], &[], &[], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        assert_eq!(open_suspects_project(None, &p.root().join("src")).unwrap().root(), p.root());
    }

    #[test]
    fn rit_relative_path_is_resolved_from_cwd() {
        let p = TestProject::with_rows("open-suspects-path", &[], &[], &[], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        assert_eq!(open_suspects_project(Some("src"), p.root()).unwrap().root(), p.root());
    }

    #[test]
    fn rit_no_index_reports_resolved_start() {
        let p = TempDir::new("open-suspects-no-index");
        std::fs::create_dir(p.path.join("src")).unwrap();
        assert_eq!(open_suspects_project(Some("src"), &p.path).err().unwrap(), format!("✗ No CodeGraph index at or above {}. Run `tessera init` in the project first.", p.path.join("src").display()));
    }
}
