//! Argument handling before any index is looked for; in `integration`, a folder without an index through the command,
//! and the answers over real temp indexes as the server gives them (`serve`).

use super::cycles_command;
use ::cli_support::UNICODE_GLYPHS;
use std::path::Path;

fn run(args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = cycles_command(&args, Path::new("/"), &UNICODE_GLYPHS, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_flags_print_help_without_an_index() {
    for flag in ["-h", "--help"] {
        assert_eq!(run(&[flag]), (0, "Usage: tessera cycles [options] [path]\n\nList circular imports between files (exits 1 when there are any)\n\nOptions:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n".to_string(), String::new()));
    }
}

#[test]
fn zut_unknown_option_is_rejected_before_index_lookup() {
    assert_eq!(run(&["--bogus"]), (1, String::new(), "error: unknown option '--bogus'\n".to_string()));
}

#[test]
fn zut_two_positionals_are_rejected_before_index_lookup() {
    assert_eq!(run(&["first", "second"]), (1, String::new(), "error: too many arguments for 'cycles'. Expected 1 argument but got 2.\n".to_string()));
}

/// The fork's end-to-end cases (fork 4fdda779 __tests__/cli-cycles.test.ts), each on a fresh temp folder: every rit_
/// case except the unreadable-index one builds a real index with the index lane's cold build, and the server's answer
/// reads it through the store and graph crates.
mod integration {
    use super::*;
    use crate::nav_commands::nav_cli_command_tests::integration::serve;
    use ::index::{build_project_index, IndexOptions};
    use ::shared::test_support::TempDir;
    use ::shared::Language;
    use ::store::location::{database_path, is_initialized};
    use ::tool_support::project::test_project::TestProject;
    use std::time::Duration;

    /// The fork's `indexProject` (cli-cycles.test.ts:23-33): writes `files` under a fresh folder and builds its index.
    fn indexed(label: &str, files: &[(String, String)]) -> TempDir {
        let tmp = TempDir::new(label);
        for (rel, content) in files {
            let path = tmp.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        let db = database_path(&tmp.path);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        let built = build_project_index(&tmp.path, &db, &IndexOptions::default(), Duration::from_secs(30), &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        tmp
    }

    fn files(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(rel, content)| ((*rel).to_string(), (*content).to_string())).collect()
    }

    /// The fork's `ring` (cli-cycles.test.ts:35-43): `count` files, each importing the next, the last the first.
    fn ring(count: usize) -> Vec<(String, String)> {
        (0..count)
            .map(|i| {
                let next = (i + 1) % count;
                (format!("src/f{i:02}.ts"), format!("import {{ f{next} }} from './f{next:02}';\nexport function f{i}() {{ return f{next}(); }}\n"))
            })
            .collect()
    }

    fn run_in(dir: &TempDir, extra: &[&str]) -> (i32, String, String) {
        let root = dir.path.to_str().unwrap();
        serve("cycles", &[&[root], extra].concat(), &dir.path)
    }

    const A_TO_B: (&str, &str) = ("src/a.ts", "import { b } from './b';\nexport function a() { return b(); }\n");
    const B_TO_A: (&str, &str) = ("src/b.ts", "import { a } from './a';\nexport function b() { return a(); }\n");

    #[test]
    fn zit_a_folder_without_an_index_fails_plainly() {
        // fork 4fdda779 __tests__/cli-cycles.test.ts:111
        // No index data folder at or above it (a temp folder may lie under a home holding a `.codegraph` folder).
        let expected = "✗ CodeGraph not initialized in /tessera-cycles-no-index\n".to_string();
        assert_eq!(run(&["/tessera-cycles-no-index"]), (1, String::new(), expected));
    }

    #[test]
    fn rit_a_circular_import_lists_its_files_and_exits_one() {
        // fork 4fdda779 __tests__/cli-cycles.test.ts:55
        let dir = indexed("cycles-ring", &files(&[A_TO_B, B_TO_A, ("src/plain.ts", "import { a } from './a';\nexport const plain = a;\n")]));
        let (status, out, _) = run_in(&dir, &[]);
        assert_eq!(status, 1);
        assert!(out.contains("Circular imports: 1 group, 2 files"), "{out}");
        assert!(out.contains("src/a.ts") && out.contains("src/b.ts"), "{out}");
        assert!(!out.contains("src/plain.ts"), "{out}");
    }

    #[test]
    fn rit_json_prints_the_whole_report_and_still_exits_one() {
        // fork 4fdda779 __tests__/cli-cycles.test.ts:70
        let dir = indexed("cycles-json", &files(&[A_TO_B, B_TO_A]));
        let (status, out, _) = run_in(&dir, &["--json"]);
        assert_eq!(status, 1);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap(), serde_json::json!({"count": 1, "cycles": [["src/a.ts", "src/b.ts"]]}));
    }

    #[test]
    fn rit_a_project_without_cycles_says_so_and_exits_zero() {
        // fork 4fdda779 __tests__/cli-cycles.test.ts:81
        let dir = indexed("cycles-clean", &files(&[("src/a.ts", "export function a() { return 1; }\n"), B_TO_A]));
        let (status, out, _) = run_in(&dir, &[]);
        assert_eq!(status, 0);
        assert!(out.contains("No circular imports found"), "{out}");
        let (status, out, _) = run_in(&dir, &["--json"]);
        assert_eq!(status, 0);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap(), serde_json::json!({"count": 0, "cycles": []}));
    }

    #[test]
    fn rit_a_long_group_shows_its_first_files_and_json_all_of_them() {
        // fork 4fdda779 __tests__/cli-cycles.test.ts:96
        let dir = indexed("cycles-long", &ring(14));
        let (status, out, _) = run_in(&dir, &[]);
        assert_eq!(status, 1);
        assert!(out.contains("1. 14 files"), "{out}");
        assert!(out.contains("src/f11.ts"), "{out}");
        assert!(!out.contains("src/f12.ts"), "{out}");
        assert!(out.contains("... and 2 more (--json lists them all)"), "{out}");
        let parsed: serde_json::Value = serde_json::from_str(&run_in(&dir, &["--json"]).1).unwrap();
        let cycles = parsed["cycles"].as_array().unwrap();
        assert_eq!(cycles.len(), 1);
        assert_eq!(cycles[0].as_array().unwrap().len(), 14);
    }

    #[test]
    fn rit_an_unreadable_index_is_a_cycles_failure_not_an_empty_report() {
        // The "cycles failed" error (fork 4fdda779 src/bin/codegraph.ts:3197): page one's b-tree type set to 0.
        let project = TestProject::new("cycles-corrupt", &[("src/a.ts", Language::Typescript, 2)], false);
        let db = database_path(project.root());
        let wal = std::fs::metadata(format!("{}-wal", db.display())).map_or(0, |meta| meta.len());
        assert_eq!(wal, 0, "a live WAL would shadow page one");
        let mut bytes = std::fs::read(&db).unwrap();
        bytes[100] = 0;
        std::fs::write(&db, bytes).unwrap();
        assert!(is_initialized(project.root()), "a corrupt page one still counts as initialized");
        let (status, out, err) = serve("cycles", &[], project.root());
        assert_eq!((status, out.as_str()), (1, ""), "{err}");
        assert!(err.starts_with("✗ cycles failed: "), "{err}");
    }
}
