//! The explore command's CLI and handler boundary.

mod integration {
    use ::cli_support::ASCII_GLYPHS;
    use ::index::{index_repo, IndexOptions};
    use ::search::search::corpus::SearchWriter;
    use ::shared::{test_support::TempDir, PROGRAM_NAME};
    use ::store::{location::database_path, Store};
    use ::tool_explore::handlers::explore::handle_explore;
    use ::tool_support::project::IndexedProject;
    use serde_json::json;
    use std::path::Path;

    use crate::explore_commands::explore_command;

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let status = explore_command(&args, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn indexed(label: &str) -> TempDir {
        let dir = TempDir::new(label);
        std::fs::write(dir.path.join("alpha.ts"), "export function alphaFlow() { return 1; }\n").unwrap();
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    #[test]
    fn zit_fresh_is_an_unknown_option() {
        assert_eq!(run(&["alpha", "--fresh"], Path::new("/")),
                   (1, String::new(), "error: unknown option '--fresh'\n".into()));
    }

    #[test]
    fn zit_checkpoint_is_an_unknown_option() {
        assert_eq!(run(&["alpha", "--checkpoint"], Path::new("/")),
                   (1, String::new(), "error: unknown option '--checkpoint'\n".into()));
    }

    #[test]
    fn zit_missing_query_is_reported_on_stderr() {
        assert_eq!(run(&[], Path::new("/")),
                   (1, String::new(), "error: missing required argument 'query'\n".into()));
    }

    #[test]
    fn zit_missing_max_files_value_is_reported_on_stderr() {
        assert_eq!(run(&["alpha", "--max-files"], Path::new("/")),
                   (1, String::new(), "error: option '--max-files <number>' argument missing\n".into()));
    }

    #[test]
    fn zit_both_help_flags_print_commander_help() {
        let help = format!("Usage: {PROGRAM_NAME} explore [options] <query...>\n\n\
            Explore an area: relevant symbols' source + call paths in one shot (same output\n\
            as the codegraph_explore MCP tool)\n\nOptions:\n\
            \x20 -p, --path <path>     Project path\n\
            \x20 --max-files <number>  Maximum number of files to include source from\n\
            \x20 -h, --help            display help for command\n");
        for flag in ["-h", "--help"] {
            assert_eq!(run(&[flag], Path::new("/")), (0, help.clone(), String::new()), "{flag}");
        }
    }

    fn not_initialized(path: &Path) -> String {
        format!("{} CodeGraph isn't available here — no .codegraph/ index exists in {}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable CodeGraph with '{PROGRAM_NAME} init'.)\n", ASCII_GLYPHS.err, path.display())
    }

    #[test]
    fn zit_explicit_uninitialized_path_reports_guidance() {
        let dir = TempDir::new("explore-uninitialized-path");
        assert_eq!(run(&["alpha", "-p", dir.path.to_str().unwrap()], Path::new("/")),
                   (1, String::new(), not_initialized(&dir.path)));
    }

    #[test]
    fn zit_uninitialized_cwd_reports_guidance() {
        let dir = TempDir::new("explore-uninitialized-cwd");
        assert_eq!(run(&["alpha"], &dir.path), (1, String::new(), not_initialized(&dir.path)));
    }

    #[test]
    fn zit_indexed_project_prints_the_handler_answer_and_a_newline() {
        let dir = indexed("explore-cli-answer");
        let project = IndexedProject::open(&dir.path).unwrap();
        let args = json!({"query": "alpha Flow", "maxFiles": 2});
        let answer = handle_explore(&project, args.as_object().unwrap(), None);
        assert!(!answer.is_error, "{}", answer.content[0].text);
        assert_eq!(run(&["alpha", "Flow", "--max-files", "2files"], &dir.path),
                   (0, format!("{}\n", answer.content[0].text), String::new()));
        project.close().unwrap();
    }

    #[test]
    fn zit_handler_error_is_printed_on_stdout_and_exits_one() {
        let dir = indexed("explore-cli-error");
        assert_eq!(run(&[""], &dir.path),
                   (1, "Error: query must be a non-empty string\n".into(), String::new()));
    }
}
