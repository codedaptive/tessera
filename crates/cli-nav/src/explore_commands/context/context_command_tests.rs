//! The context command's CLI and context-builder boundary.

use ::cli_support::ASCII_GLYPHS;
use ::shared::PROGRAM_NAME;
use std::path::Path;

use crate::explore_commands::context_command;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = context_command(&args, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_invalid_max_nodes_has_exact_diagnostic() {
    for value in ["NaN", "0", "-2"] {
        assert_eq!(run(&["--max-nodes", value, "task"], Path::new("/")),
            (1, String::new(), format!("{} --max-nodes expects a positive integer, got \"{value}\".\n", ASCII_GLYPHS.err)), "{value}");
    }
}

#[test]
fn zut_format_is_validated_before_max_nodes_and_initialization() {
    assert_eq!(run(&["--format", "yaml", "--max-nodes", "no", "task"], Path::new("/")),
        (1, String::new(), format!("{} Unknown format \"yaml\" — use \"markdown\" or \"json\".\n", ASCII_GLYPHS.err)));
}

#[test]
fn zut_max_nodes_is_validated_before_initialization() {
    assert_eq!(run(&["--max-nodes", "no", "task"], Path::new("/")),
        (1, String::new(), format!("{} --max-nodes expects a positive integer, got \"no\".\n", ASCII_GLYPHS.err)));
}

#[test]
fn zut_missing_task_is_a_commander_error() {
    assert_eq!(run(&[], Path::new("/")),
        (1, String::new(), "error: missing required argument 'task'\n".into()));
}

#[test]
fn zut_help_flags_print_commander_help_without_a_task() {
    let help = format!("Usage: {PROGRAM_NAME} context [options] <task...>\n\n\
        Build context for a task: relevant symbols, relationships, and code blocks\n\nOptions:\n\
        \x20 -p, --path <path>         Project path\n\
        \x20 -f, --format <format>     Output format: markdown or json (default:\n\
        \x20                           \"markdown\")\n\
        \x20 -n, --max-nodes <number>  Maximum number of symbols to include\n\
        \x20 --no-code                 Omit code blocks (structure only)\n\
        \x20 -h, --help                display help for command\n");
    for flag in ["-h", "--help"] {
        assert_eq!(run(&[flag], Path::new("/")), (0, help.clone(), String::new()), "{flag}");
    }
}

mod integration {
    use super::run;
    use ::cli_support::ASCII_GLYPHS;
    use ::index::{index_repo, IndexOptions};
    use ::search::search::corpus::SearchWriter;
    use ::shared::test_support::TempDir;
    use ::store::{location::database_path, Store};
    use ::tool_explore::explore::context::{
        build_call_paths_section, build_low_confidence_note, build_task_context,
        find_relevant_context, format_context_as_markdown, BuildContextOptions,
        FindRelevantContextOptions,
    };
    use ::tool_support::project::IndexedProject;
    use serde_json::Value;
    use std::path::Path;

    const TASK: &[&str] = &["parseToken", "expiry", "handling"];

    fn indexed(label: &str) -> TempDir {
        indexed_source(label, concat!(
            "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
            "export function parseTokenExpiry(t: string){ return Date.parse(t); }\n",
        ))
    }

    fn indexed_source(label: &str, source: &str) -> TempDir {
        let dir = TempDir::new(label);
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/auth.ts"), source).unwrap();
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    fn json(args: &[&str], cwd: &Path) -> Value {
        let (status, out, err) = run(args, cwd);
        assert_eq!((status, err.as_str()), (0, ""));
        assert!(out.ends_with('\n'));
        serde_json::from_str(&out).unwrap()
    }

    #[test]
    fn rit_json_format_has_query_nodes_and_code_blocks() {
        let dir = indexed("context-json");
        let value = json(&["--format", "json", TASK[0], TASK[1], TASK[2]], &dir.path);
        assert_eq!(value["query"], "parseToken expiry handling");
        assert!(!value["nodes"].as_array().unwrap().is_empty());
        assert!(!value["codeBlocks"].as_array().unwrap().is_empty());
    }

    #[test]
    fn rit_path_flag_answers_for_the_indexed_project_from_another_cwd() {
        let dir = indexed("context-path");
        let value = json(&["-p", dir.path.to_str().unwrap(), "--format", "json", TASK[0], TASK[1], TASK[2]], Path::new("/"));
        assert_eq!(value["query"], "parseToken expiry handling");
        assert!(!value["nodes"].as_array().unwrap().is_empty());
    }

    #[test]
    fn rit_max_nodes_one_bounds_the_symbol_set() {
        let dir = indexed("context-max-one");
        let value = json(&["--format", "json", "--max-nodes", "1", TASK[0], TASK[1], TASK[2]], &dir.path);
        assert_eq!(value["nodes"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn rit_no_code_omits_blocks_but_preserves_nodes() {
        let dir = indexed("context-no-code");
        let value = json(&["--format", "json", "--max-nodes", "8", "--no-code", TASK[0], TASK[1], TASK[2]], &dir.path);
        assert_eq!(value["codeBlocks"], serde_json::json!([]));
        assert!(!value["nodes"].as_array().unwrap().is_empty());
    }

    #[test]
    fn rit_default_format_is_markdown() {
        let dir = indexed("context-markdown");
        let (status, out, err) = run(TASK, &dir.path);
        assert_eq!((status, err.as_str()), (0, ""));
        assert!(out.contains("## Code Context"));
        assert!(out.contains("**Query:** parseToken expiry handling"));
        assert!(out.ends_with('\n'));
    }

    #[test]
    fn zit_uninitialized_project_has_exact_diagnostic() {
        let dir = TempDir::new("context-uninitialized");
        assert_eq!(run(&["some", "task"], &dir.path),
            (1, String::new(), format!("{} CodeGraph not initialized in {}\n", ASCII_GLYPHS.err, dir.path.display())));
    }

    #[test]
    fn zit_unknown_format_has_exact_diagnostic() {
        let dir = indexed("context-bad-format");
        assert_eq!(run(&["--format", "yaml", "task"], &dir.path),
            (1, String::new(), format!("{} Unknown format \"yaml\" — use \"markdown\" or \"json\".\n", ASCII_GLYPHS.err)));
    }

    #[test]
    fn zit_max_nodes_accepts_decimal_prefix_like_parse_int() {
        let dir = TempDir::new("context-parse-int");
        assert_eq!(run(&["--max-nodes", "3abc", "task"], &dir.path),
            (1, String::new(), format!("{} CodeGraph not initialized in {}\n", ASCII_GLYPHS.err, dir.path.display())));
    }

    fn expected_markdown(project: &IndexedProject, query: &str) -> (String, bool, bool) {
        let relevant = find_relevant_context(project, query, &FindRelevantContextOptions::default()).unwrap();
        let low = relevant.low_confidence;
        let context = build_task_context(query, relevant.subgraph, &BuildContextOptions::default(),
            &mut |node| Ok(::tool_node::handlers::node::node_code(project, node))).unwrap();
        let paths: Vec<String> = context.entry_points.iter().map(|n| n.file_path.clone())
            .chain(context.subgraph.nodes().iter().map(|n| n.file_path.clone()))
            .chain(context.code_blocks.iter().map(|b| b.file_path.clone())).collect();
        let predicate = project.graph().generated_file_predicate(&paths);
        let call_paths = build_call_paths_section(&context.subgraph);
        let has_call_paths = !call_paths.is_empty();
        let note = if low { build_low_confidence_note(&context.entry_points) } else { String::new() };
        (format!("{}{call_paths}{note}\n", format_context_as_markdown(&context, &*predicate)), low, has_call_paths)
    }

    #[test]
    fn rit_markdown_composes_formatter_and_call_paths_with_final_newline() {
        let dir = indexed_source("context-composition", concat!(
            "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
            "export function parseTokenExpiry(t: string){ return parseExpiryValue(t); }\n",
            "export function parseExpiryValue(t: string){ return Date.parse(t); }\n",
        ));
        let project = IndexedProject::open(&dir.path).unwrap();
        let (expected, _, has_call_paths) = expected_markdown(&project, "parseToken parseTokenExpiry parseExpiryValue");
        assert!(has_call_paths, "fixture must exercise the call-path section");
        assert_eq!(run(&["parseToken", "parseTokenExpiry", "parseExpiryValue"], &dir.path), (0, expected, String::new()));
        project.close().unwrap();
    }

    #[test]
    fn rit_markdown_includes_low_confidence_note_when_retrieval_is_weak() {
        let dir = indexed("context-low-confidence");
        let project = IndexedProject::open(&dir.path).unwrap();
        let (expected, low, _) = expected_markdown(&project, "expiry banana");
        assert!(low, "fixture must produce low-confidence retrieval");
        assert_eq!(run(&["expiry", "banana"], &dir.path), (0, expected, String::new()));
        project.close().unwrap();
    }
}
