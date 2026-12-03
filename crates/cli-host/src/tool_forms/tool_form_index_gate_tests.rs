mod integration {
    use super::super::tool_form_index_gate::ToolFormIndexGate;
    use server_core::protocol::CliIndexGate;
    use shared::{test_repo::init_repo, Language};
    use tool_support::project::test_project::TestProject;
    use tool_support::registry::index_root_fixture_tests::open_table;

    /// A git repository whose index holds `vendor/child/src/deep/sub/leaf.ts` when `covered`, with the ignored
    /// repository `vendor/child` nested in it.
    fn nested(covered: bool) -> TestProject {
        let files = if covered { vec![("vendor/child/src/deep/sub/leaf.ts", Language::Typescript, 1)] } else { vec![] };
        let p = TestProject::new("blast-gate-nested", &files, false);
        init_repo(p.root());
        std::fs::write(p.root().join(".gitignore"), "vendor/\n").unwrap();
        init_repo(&p.root().join("vendor/child"));
        p
    }

    #[test]
    fn rit_uncovered_only_for_a_nested_repository_the_index_holds_nothing_under() {
        let rows = [
            ("codegraph_blast", false, "vendor/child", true),
            ("codegraph_orphans", false, "vendor/child", true),
            ("codegraph_explore", false, "vendor/child", false),
            ("codegraph_blast", true, "vendor/child", false),
            ("codegraph_orphans", true, "vendor/child", false),
            ("codegraph_blast", false, "src", false),
        ];
        for (tool, covered, start, expected) in rows {
            let p = nested(covered);
            let uncovered = ToolFormIndexGate.uncovered(tool, &p.root().join(start), p.root(), &open_table());
            assert_eq!(uncovered, expected, "{tool} covered={covered} {start}");
        }
    }
}
