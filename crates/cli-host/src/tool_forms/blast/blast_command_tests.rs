mod integration {
    use super::super::blast_command::blast_command;
    use cli_support::ASCII_GLYPHS;
    use shared::{test_repo::{git, init_repo}, test_support::TempDir, PROGRAM_NAME};
    use std::path::Path;
    use tool_support::project::test_project::TestProject;

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = blast_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn fixture() -> TestProject {
        let p = TestProject::with_rows("cli-blast", &[], &[], &[], false);
        init_repo(p.root());
        p
    }

    fn tagged_fixture() -> TestProject {
        let p = fixture();
        git(p.root(), &["tag", "C1"]);
        std::fs::write(p.root().join("src/deep/sub/leaf.ts"), "export const leaf = 2;\n").unwrap();
        git(p.root(), &["add", "src/deep/sub/leaf.ts"]);
        git(p.root(), &["commit", "-q", "-m", "C2"]);
        p
    }

    #[test]
    fn rit_base_ref_text_report_succeeds() {
        let p = tagged_fixture();
        let (code, out, err) = run(&["--base", "C1"], p.root());
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out.lines().next(), Some("blast radius — C1...HEAD (depth 2)"));
    }

    #[test]
    fn rit_base_ref_json_report_has_expected_depth_and_basis() {
        let p = tagged_fixture();
        let (code, out, err) = run(&["--base=C1", "--format=json"], p.root());
        assert_eq!((code, err.as_str()), (0, ""));
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(json["basis"], "C1...HEAD");
        assert_eq!(json["depth"], 2);
    }

    #[test]
    fn rit_ignored_nested_repository_without_index_reports_child() {
        let p = fixture();
        std::fs::write(p.root().join(".gitignore"), "vendor/\n").unwrap();
        let child = p.root().join("vendor/child");
        init_repo(&child);
        let expected = format!("✗ no CodeGraph index at {} — run `{PROGRAM_NAME} init` first\n", child.display());
        assert_eq!(run(&["-p", child.to_str().unwrap()], p.root()), (1, String::new(), expected.clone()));
        assert_eq!(run(&[], &child), (1, String::new(), expected));
    }

    #[test]
    fn zit_missing_base_is_reported_before_root_lookup() {
        let p = TempDir::new("blast-parse");
        assert_eq!(run(&["--base"], &p.path), (1, String::new(), "error: option '-b, --base <ref>' argument missing\n".into()));
    }

    #[test]
    fn zit_unknown_option_is_refused_before_root_lookup() {
        let p = TempDir::new("blast-unknown");
        let dir = p.path.to_str().unwrap();
        assert_eq!(run(&["--formt", "json", "-p", dir], &p.path), (1, String::new(), "error: unknown option '--formt'\n".into()));
    }

    #[test]
    fn zit_positional_is_refused_before_root_lookup() {
        let p = TempDir::new("blast-positional");
        let dir = p.path.to_str().unwrap();
        assert_eq!(run(&["foo", "-p", dir], &p.path), (1, String::new(), "error: too many arguments for 'blast'. Expected 0 arguments but got 1.\n".into()));
    }

    #[test]
    fn rit_missing_index_reports_start_path() {
        let p = TempDir::new("blast-no-index");
        assert_eq!(run(&[], &p.path), (1, String::new(), format!("✗ no CodeGraph index at {} — run `{PROGRAM_NAME} init` first\n", p.path.display())));
    }

    #[test]
    fn rit_unknown_base_is_stderr_and_failure() {
        let p = fixture();
        let (code, out, err) = run(&["--base", "nope"], p.root());
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("base ref \"nope\" is not in this checkout"));
    }

    #[test]
    fn rit_zero_depth_is_rejected() {
        let p = fixture();
        let (code, out, err) = run(&["--depth", "0"], p.root());
        assert_eq!((code, out.as_str(), err.as_str()), (1, "", "✗ --depth must be a positive number or \"all\", got \"0\"\n"));
    }

    #[test]
    fn rit_nonnumeric_depth_is_rejected() {
        let p = fixture();
        let (code, out, err) = run(&["--depth", "abc"], p.root());
        assert_eq!((code, out.as_str(), err.as_str()), (1, "", "✗ --depth must be a positive number or \"all\", got \"abc\"\n"));
    }

    #[test]
    fn rit_unsupported_format_is_rejected() {
        let p = fixture();
        let (code, out, err) = run(&["--format", "xml"], p.root());
        assert_eq!((code, out.as_str(), err.as_str()), (1, "", "✗ --format must be text, markdown or json, got \"xml\"\n"));
    }

    #[test]
    fn rit_json_defaults_to_depth_two() {
        let p = fixture();
        let (code, out, err) = run(&["--format=json"], p.root());
        assert_eq!((code, err.as_str()), (0, ""));
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(json["depth"], 2);
        assert!(out.ends_with('\n'));
    }

    #[test]
    fn rit_ordinary_subdirectory_resolves_to_parent_index() {
        let p = fixture();
        let (code, out, err) = run(&[], &p.root().join("src"));
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out.lines().next(), Some("blast radius — working tree vs HEAD (depth 2)"));
    }
}
