//! The orphans command's CLI side: its refusals, all answered before any index is looked for. Its no-index line and
//! its answers through the server are the integration tests in crates/tessera/tests/server/orphans_cli.rs and
//! crates/tessera/tests/cli/tool_form_commands.rs.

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
        assert_eq!(run(&["--bogus"], Path::new(".")), (1, String::new(), "error: unknown option '--bogus'\n".into()));
    }

    #[test]
    fn zit_missing_or_empty_base_is_refused_before_index_lookup() {
        let p = TempDir::new("cli-orphans-base-no-index");
        let dir = p.path.to_str().unwrap();
        let refusal = "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n";
        for args in [&["-p", dir][..], &["--base", "", "-p", dir]] {
            assert_eq!(run(args, &p.path), (1, String::new(), refusal.into()), "{args:?}");
        }
    }
}
