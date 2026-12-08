//! `NavCliCommand` as the server runs it: a `codegraph/cliCommand` request answered from an open-project table that
//! opens indexes as the server's does (`open_indexed_project`). `serve` is the harness the commands' own tests use
//! for their answers over a real index.

pub(in crate::nav_commands) mod integration {
    use super::super::NavCliCommand;
    use ::cli_support::{GlyphChoice, UNICODE_GLYPHS};
    use ::server_core::projects::OpenProjects;
    use ::server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
    use ::shared::test_support::TempDir;
    use ::shared::Language;
    use ::tool_support::project::open_indexed_project;
    use ::tool_support::project::test_project::TestProject;
    use serde_json::{json, Value};
    use std::path::Path;
    use std::sync::Arc;

    fn request(command: &str, args: &[&str], root: &Path, glyphs: Value) -> (i32, String, String) {
        let request = CliCommandRequest {
            command: command.to_string(),
            args: args.iter().map(|arg| (*arg).to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            glyphs,
            env: Default::default(),
            stdin: None,
        };
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
        let answer = NavCliCommand.answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
        (answer.exit_code, answer.stdout, answer.stderr)
    }

    /// `command args` answered by the server from the index at `root`, in Unicode glyphs: status, stdout, stderr.
    pub(in crate::nav_commands) fn serve(command: &str, args: &[&str], root: &Path) -> (i32, String, String) {
        request(command, args, root, serde_json::to_value(GlyphChoice::of(&UNICODE_GLYPHS)).unwrap())
    }

    #[test]
    fn zit_the_server_answers_from_the_index_root_and_says_what_stopped_it() {
        let project = TestProject::new("nav-cli-command", &[("src/a.ts", Language::Typescript, 2)], false);
        let none = TempDir::new("nav-cli-command-none");
        let ascii = json!({"unicode": false, "colors": false, "clackUnicode": false});
        for (command, args, root, glyphs, code, out, err) in [
            ("cycles", &[][..], project.root(), None, 0, "✓ No circular imports found\n", ""),
            ("cycles", &[][..], project.root(), Some(ascii), 0, "[OK] No circular imports found\n", ""),
            ("cycles", &["--bogus"][..], project.root(), None, 1, "", "error: unknown option '--bogus'\n"),
            // The object's first member is the listing from a settled read, complete or incomplete.
            ("files", &["--json"][..], project.root(), None, 0, "{\n  \"files\": [\n    {\n", ""),
            ("cycles", &[][..], none.path.as_path(), None, 1, "", "✗ cycles failed: Could not open the CodeGraph database at "),
            ("callers", &["x"][..], project.root(), Some(json!("plain")), 1, "", "callers failed: the request's glyphs are not a glyph choice: "),
        ] {
            let (status, stdout, stderr) = match glyphs {
                Some(glyphs) => request(command, args, root, glyphs),
                None => serve(command, args, root),
            };
            assert_eq!(status, code, "{command} {args:?}: {stderr}");
            assert!(stdout.starts_with(out) && (out.is_empty() == stdout.is_empty()), "{command} {args:?}: {stdout}");
            assert!(stderr.starts_with(err) && (err.is_empty() == stderr.is_empty()), "{command} {args:?}: {stderr}");
        }
    }
}
