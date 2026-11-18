mod integration {
    use super::super::orphans_command::orphans_command;
    use cli_support::ASCII_GLYPHS;
    use shared::test_support::TempDir;
    use std::path::Path;

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = orphans_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn zit_unknown_option_is_rejected_before_project_lookup() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = orphans_command(&["--bogus".into()], Path::new("."), &ASCII_GLYPHS, &mut out, &mut err);
        assert_eq!(code, 1);
        assert_eq!(out, b"");
        assert_eq!(err, b"error: unknown option '--bogus'\n");
    }

    #[test]
    fn zit_missing_base_is_refused_before_index_lookup() {
        let p = TempDir::new("cli-orphans-missing-base-no-index");
        let dir = p.path.to_str().unwrap();
        assert_eq!(
            run(&["-p", dir], &p.path),
            (1, String::new(), "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n".into())
        );
    }

    #[test]
    fn zit_empty_base_is_refused_before_index_lookup() {
        let p = TempDir::new("cli-orphans-empty-base-no-index");
        let dir = p.path.to_str().unwrap();
        assert_eq!(
            run(&["--base", "", "-p", dir], &p.path),
            (1, String::new(), "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n".into())
        );
    }

    #[test]
    fn zit_missing_index_reports_start_path() {
        let p = TempDir::new("cli-orphans-no-index");
        let dir = p.path.to_str().unwrap();
        let expected = format!("✗ no CodeGraph index at {} — run `tessera init` first\n", p.path.display());
        assert_eq!(run(&["--base", "C1", "-p", dir], &p.path), (1, String::new(), expected));
    }
}
