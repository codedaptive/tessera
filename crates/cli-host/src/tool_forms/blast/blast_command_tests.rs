//! The blast command's CLI side: its refusals, all answered before any index is looked for. Its no-index line and
//! its answers through the server are the integration tests in crates/tessera/tests/cli/tool_form_commands.rs.

mod integration {
    use super::super::blast_command::blast_command;
    use cli_support::ASCII_GLYPHS;
    use shared::test_support::TempDir;
    use std::path::Path;

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = blast_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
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
}
