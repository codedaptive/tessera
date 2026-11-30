mod integration {
    use super::super::open_tool_form_project::open_tool_form_project;
    use repo_state::GitVcs;
    use server_core::projects::ProjectHandle;
    use shared::{test_repo::init_repo, test_support::TempDir, Language, PROGRAM_NAME};
    use tool_support::project::test_project::TestProject;

    fn nested(covered: bool) -> TestProject {
        let files = if covered { vec![("vendor/child/src/deep/sub/leaf.ts", Language::Typescript, 1)] } else { vec![] };
        let p = TestProject::new("open-blast-nested", &files, false);
        init_repo(p.root());
        std::fs::write(p.root().join(".gitignore"), "vendor/\n").unwrap();
        init_repo(&p.root().join("vendor/child"));
        p
    }

    #[test]
    fn rit_ignored_uncovered_nested_repo_reports_start() {
        let p = nested(false);
        let child = p.root().join("vendor/child");
        assert_eq!(open_tool_form_project(&GitVcs::default(), &child).err().unwrap(), format!("✗ no CodeGraph index at {} — run `{PROGRAM_NAME} init` first", child.display()));
    }

    #[test]
    fn rit_covered_nested_repo_uses_parent_index() {
        let p = nested(true);
        let child = p.root().join("vendor/child");
        assert_eq!(open_tool_form_project(&GitVcs::default(), &child).unwrap().root(), p.root());
    }

    #[test]
    fn rit_ordinary_subdirectory_uses_parent_index() {
        let p = nested(false);
        assert_eq!(open_tool_form_project(&GitVcs::default(), &p.root().join("src")).unwrap().root(), p.root());
    }

    #[test]
    fn rit_no_index_reports_start() {
        let p = TempDir::new("open-blast-no-index");
        assert_eq!(open_tool_form_project(&GitVcs::default(), &p.path).err().unwrap(), format!("✗ no CodeGraph index at {} — run `{PROGRAM_NAME} init` first", p.path.display()));
    }
}
