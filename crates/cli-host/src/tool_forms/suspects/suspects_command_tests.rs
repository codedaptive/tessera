mod integration {
    use super::super::suspects_command::suspects_command;
    use cli_support::ASCII_GLYPHS;
    use shared::test_support::TempDir;
    use std::path::Path;

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = suspects_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_no_index_reports_resolved_start() {
        let p = TempDir::new("suspects-unindexed");
        assert_eq!(run(&["-p", p.path.to_str().unwrap()], &p.path), (1, String::new(), format!("✗ No CodeGraph index at or above {}. Run `tessera init` in the project first.\n", p.path.display())));
    }

    #[test]
    fn rit_invalid_limit_is_reported_before_root_lookup() {
        let p = TempDir::new("suspects-limit");
        for value in ["0", "x"] {
            assert_eq!(run(&["-l", value], &p.path), (1, String::new(), format!("✗ --limit must be a positive integer or \"all\", got \"{value}\".\n")));
        }
    }

    #[test]
    fn rit_invalid_edges_is_reported_before_root_lookup() {
        let p = TempDir::new("suspects-edges");
        for value in ["-1", "x"] {
            assert_eq!(run(&["-e", value], &p.path), (1, String::new(), format!("✗ --edges must be a non-negative integer, got \"{value}\".\n")));
        }
    }

    #[test]
    fn rit_limit_is_validated_before_edges() {
        let p = TempDir::new("suspects-order");
        assert_eq!(run(&["-l", "0", "-e", "x"], &p.path), (1, String::new(), "✗ --limit must be a positive integer or \"all\", got \"0\".\n".into()));
    }

    #[test]
    fn zit_positional_arguments_are_rejected() {
        let p = TempDir::new("suspects-positional");
        assert_eq!(run(&["unexpected"], &p.path), (1, String::new(), "error: too many arguments for 'suspects'. Expected 0 arguments but got 1.\n".into()));
    }

    #[test]
    fn zit_unknown_option_is_rejected() {
        let p = TempDir::new("suspects-unknown");
        assert_eq!(run(&["--bogus"], &p.path), (1, String::new(), "error: unknown option '--bogus'\n".into()));
    }
}
