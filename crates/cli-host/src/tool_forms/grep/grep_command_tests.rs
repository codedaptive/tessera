//! The grep command's CLI side: its usage and its answer for a `-p` root holding no index, both reached before any
//! server is asked.

mod integration {
    use super::super::grep_command::grep_command;
    use cli_support::ASCII_GLYPHS;
    use shared::{test_support::TempDir, PROGRAM_NAME};
    use std::path::Path;
    use tool_support::project::test_project::TestProject;

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = grep_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_explicit_unindexed_project_is_an_error() {
        let p = TempDir::new("grep-no-index");
        assert_eq!(run(&["TOKEN", "--path", p.path.to_str().unwrap()], &p.path), (1, String::new(), format!("✗ no codegraph index at {} — run {PROGRAM_NAME} init there first\n", p.path.display())));
    }

    #[test]
    fn rit_explicit_path_resolves_from_cwd_without_ancestor_walk() {
        let p = TestProject::with_rows("open-grep-explicit", &[], &[], &[], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        assert_eq!(run(&["TOKEN", "-p", "src"], p.root()), (1, String::new(), format!("✗ no codegraph index at {} — run {PROGRAM_NAME} init there first\n", p.root().join("src").display())));
    }

    #[test]
    fn zit_missing_pattern_prints_usage() {
        let p = TempDir::new("grep-usage");
        assert_eq!(run(&[], &p.path), (1, String::new(), format!("✗ missing <pattern>\nusage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched calls out of the in-edge counts)\n")));
    }
}
