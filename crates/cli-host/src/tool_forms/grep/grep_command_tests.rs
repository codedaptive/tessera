mod integration {
    use super::super::grep_command::grep_command;
    use cli_support::ASCII_GLYPHS;
    use shared::{test_support::TempDir, Language, PROGRAM_NAME};
    use std::path::Path;
    use tool_grep::grep::{format::{format_grep_result, grep_result_json, zero_hit_note}, grep_index};
    use tool_support::{project::test_project::TestProject, text_search::GrepOptions};

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = grep_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn fixture() -> TestProject {
        let project = TestProject::new("cli-grep", &[("src/app.ts", Language::Typescript, 2)], false);
        std::fs::create_dir_all(project.root().join("src")).unwrap();
        std::fs::write(project.root().join("src/app.ts"), "TOKEN MixedCase remap(verb: -dash\n").unwrap();
        project
    }

    #[test]
    fn rit_text_hits_match_formatter_with_scope() {
        let p = fixture();
        let options = GrepOptions { in_prefix: Some("src".into()), ..Default::default() };
        let result = grep_index(&p.open(), "TOKEN", &options).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["TOKEN", "--in", "src"], p.root()), (0, format_grep_result(&result), String::new()));
    }

    #[test]
    fn rit_nested_cwd_and_explicit_path_select_index() {
        let p = fixture();
        let other = TempDir::new("grep-other");
        let expected = format_grep_result(&grep_index(&p.open(), "TOKEN", &GrepOptions::default()).unwrap());
        assert_eq!(run(&["TOKEN"], &p.root().join("src")), (0, expected.clone(), String::new()));
        for flag in ["--path", "-p"] {
            assert_eq!(run(&["TOKEN", flag, p.root().to_str().unwrap()], &other.path), (0, expected.clone(), String::new()));
        }
    }

    #[test]
    fn rit_fixed_option_reaches_search() {
        let p = fixture();
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(&p.open(), "remap(verb:", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["remap(verb:", "--fixed"], p.root()), (0, format_grep_result(&result), String::new()));
    }

    #[test]
    fn rit_case_insensitive_options_reach_search() {
        let p = fixture();
        let opts = GrepOptions { ignore_case: true, ..Default::default() };
        let result = grep_index(&p.open(), "mixedcase", &opts).unwrap();
        assert!(result.total_hits > 0);
        for flag in ["-i", "--ignore-case"] {
            assert_eq!(run(&["mixedcase", flag], p.root()), (0, format_grep_result(&result), String::new()));
        }
    }

    #[test]
    fn rit_zero_hits_print_note_on_stderr() {
        let p = fixture();
        let result = grep_index(&p.open(), "zzzNoSuchThing", &GrepOptions::default()).unwrap();
        assert_eq!(result.total_hits, 0);
        assert_eq!(run(&["zzzNoSuchThing"], p.root()), (0, String::new(), format!("{}\n", zero_hit_note(&result))));
    }

    #[test]
    fn rit_json_hits_print_formatted_json_and_newline() {
        let p = fixture();
        let opts = GrepOptions { in_prefix: Some("src".into()), ..Default::default() };
        let result = grep_index(&p.open(), "TOKEN", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["TOKEN", "--in", "src", "--json"], p.root()), (0, format!("{}\n", grep_result_json(&result)), String::new()));
    }

    #[test]
    fn rit_json_zero_hits_remains_successful() {
        let p = fixture();
        let (code, out, err) = run(&["zzzNoSuchThing", "--json"], p.root());
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(json["totalHits"], 0);
        assert_eq!(json["groups"], serde_json::json!([]));
        assert_eq!(json["filesSearched"], 1);
    }

    #[test]
    fn rit_invalid_pattern_is_an_error() {
        let p = fixture();
        let (code, out, err) = run(&["remap(verb:"], p.root());
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("✗ invalid pattern \"remap(verb:\": "));
        assert!(err.ends_with('\n'));
    }

    #[test]
    fn rit_unknown_scope_is_an_error() {
        let p = fixture();
        assert_eq!(run(&["TOKEN", "--in", "src/nope"], p.root()), (1, String::new(), "✗ nothing indexed under \"src/nope/\" (or any path prefix)\n".into()));
    }

    #[test]
    fn rit_explicit_unindexed_project_is_an_error() {
        let p = TempDir::new("grep-no-index");
        assert_eq!(run(&["TOKEN", "--path", p.path.to_str().unwrap()], &p.path), (1, String::new(), format!("✗ no codegraph index at {} — run {PROGRAM_NAME} init there first\n", p.path.display())));
    }

    #[test]
    fn zit_missing_pattern_prints_usage() {
        let p = TempDir::new("grep-usage");
        assert_eq!(run(&[], &p.path), (1, String::new(), format!("✗ missing <pattern>\nusage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched calls out of the in-edge counts)\n")));
    }

    #[test]
    fn rit_command_passes_pattern_and_multiple_options() {
        let p = fixture();
        let opts = GrepOptions { in_prefix: Some("src".into()), ignore_case: true, ..Default::default() };
        let result = grep_index(&p.open(), "token", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["-i", "--in", "src", "token", "-p", p.root().to_str().unwrap()], p.root()), (0, format_grep_result(&result), String::new()));
    }

    #[test]
    fn rit_dash_pattern_after_separator_reaches_search() {
        let p = fixture();
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(&p.open(), "-dash", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["--fixed", "--", "-dash"], p.root()), (0, format_grep_result(&result), String::new()));
    }
}
