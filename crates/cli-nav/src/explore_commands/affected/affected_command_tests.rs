//! The affected command's CLI and graph-walk boundary.

use ::cli_support::ASCII_GLYPHS;
use ::shared::PROGRAM_NAME;
use std::path::Path;
use crate::explore_commands::affected_command;

fn run(args: &[&str], cwd: &Path, input: &str) -> (i32, String, String) {
    let args = args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = affected_command(&args, cwd, &ASCII_GLYPHS, &mut input.as_bytes(), &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_flags_render_commander_help() {
    let help = format!("Usage: {PROGRAM_NAME} affected [options] [files...]\n\n\
        Find test files affected by changed source files\n\nOptions:\n\
        \x20 -p, --path <path>     Project path\n\
        \x20 --stdin               Read file list from stdin (one per line)\n\
        \x20 -d, --depth <number>  Max dependency traversal depth (default: \"5\")\n\
        \x20 -f, --filter <glob>   Glob for the files that count as tests, matched against\n\
        \x20                       the whole name: \"*_test.go\" matches the file name at\n\
        \x20                       any depth, \"e2e/*.spec.ts\" that folder at any depth,\n\
        \x20                       \"/tests/**/*.py\" from the project root only\n\
        \x20 -j, --json            Output as JSON\n\
        \x20 -q, --quiet           Only output file paths, no decoration\n\
        \x20 -h, --help            display help for command\n");
    for flag in ["-h", "--help"] {
        assert_eq!(run(&[flag], Path::new("/"), ""), (0, help.clone(), String::new()));
    }
}

mod integration {
    use super::run;
    use ::cli_support::ASCII_GLYPHS;
    use ::index::{index_repo, IndexOptions};
    use ::search::search::corpus::SearchWriter;
    use ::shared::test_support::TempDir;
    use ::store::{location::database_path, Store};
    use std::path::Path;

    fn indexed(label: &str, files: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new(label);
        for (name, body) in files {
            let path = dir.path.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, body).unwrap();
        }
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    fn quiet(dir: &Path, args: &[&str]) -> Vec<String> {
        let mut options = args.to_vec();
        options.push("--quiet");
        let (status, out, err) = run(&options, dir, "");
        assert_eq!((status, err.as_str()), (0, ""));
        out.lines().map(str::to_string).collect()
    }

    fn conventions() -> TempDir {
        indexed("affected-conventions", &[
            ("go.mod", "module example.com/demo\n\ngo 1.22\n"),
            ("math.go", "package demo\n\nfunc Add(a, b int) int { return a + b }\n"),
            ("math_test.go", "package demo\n\nimport \"testing\"\n\nfunc TestAdd(t *testing.T) { if Add(1, 2) != 3 { t.Fatal(\"boom\") } }\n"),
            ("pkg/calc.py", "def add(a, b):\n    return a + b\n"),
            ("pkg/test_calc.py", "from pkg.calc import add\n\ndef test_add():\n    assert add(1, 2) == 3\n"),
            ("src/main/kotlin/app/Calc.kt", "package app\n\nclass Calc {\n    fun add(a: Int, b: Int): Int = a + b\n}\n"),
            ("src/test/kotlin/app/CalcTest.kt", "package app\n\nclass CalcTest {\n    fun addsNumbers() { Calc().add(1, 2) }\n}\n"),
            ("src/wire_format.h", "#pragma once\n\nint ByteSize(int value);\n"),
            ("src/wire_format.cc", "#include \"wire_format.h\"\n\nint ByteSize(int value) { return value; }\n"),
            ("src/wire_format_unittest.cc", "#include \"wire_format.h\"\n\nvoid ComputesByteSize() { ByteSize(1); }\n"),
            ("include/llvm/ADT/FoldingSet.h", "#pragma once\n\nint FoldingSetSize();\n"),
            ("lib/Support/FoldingSet.cpp", "#include \"llvm/ADT/FoldingSet.h\"\n\nint FoldingSetSize() { return 0; }\n"),
            ("unittests/ADT/FoldingSet.cpp", "#include \"llvm/ADT/FoldingSet.h\"\n\nvoid SizesTheSet() { FoldingSetSize(); }\n"),
        ])
    }

    fn globs() -> TempDir {
        let py = "from math_utils import add_one\n\ndef test_add_one():\n    assert add_one(1) == 2\n";
        indexed("affected-globs", &[
            ("math_utils.py", "def add_one(value):\n    return value + 1\n"),
            ("tests/test_math_utils.py", py), ("tests/unit/test_math_utils.py", py),
            ("tests/unit/deep/test_math_utils.py", py), ("other/tests/test_math_utils.py", py),
            ("checks/math_check.py", py), ("tests/test_math_utils.py.bak", "# a backup, not a test\n"),
            ("tests/.hidden.py", "# a dotfile the filter names\n"),
            ("src/login.ts", "export function login(user: string): boolean { return user.length > 0; }\n"),
            ("e2e/login.spec.ts", "import { login } from '../src/login';\ntest('logs in', () => login('a'));\n"),
            ("apps/web/e2e/login.spec.ts", "import { login } from '../../../src/login';\ntest('logs in', () => login('a'));\n"),
            ("xe2e/login.spec.ts", "import { login } from '../src/login';\ntest('logs in', () => login('a'));\n"),
        ])
    }

    /// The fork's `cli-affected-paths` fixture: src/util.ts ← src/helper.ts ← src/helper.test.ts.
    fn fork_paths(label: &str) -> TempDir {
        indexed(label, &[
            ("src/util.ts", "export function util(x: number){ return x + 1; }\n"),
            ("src/helper.ts", "import { util } from './util';\nexport function helper(){ return util(1); }\n"),
            ("src/helper.test.ts", "import { helper } from './helper';\ntest('t', () => helper());\n"),
        ])
    }

    #[test]
    fn zit_path_spellings_find_transitive_test() {
        let dir = fork_paths("affected-paths");
        let absolute = dir.path.join("src/util.ts");
        for path in ["src/util.ts", "./src/util.ts", absolute.to_str().unwrap()] {
            assert_eq!(quiet(&dir.path, &[path]), ["src/helper.test.ts"]);
        }
    }

    #[test]
    fn zit_depth_flag_bounds_the_walk() {
        let dir = fork_paths("affected-depth");
        assert!(quiet(&dir.path, &["src/util.ts", "--depth", "1"]).is_empty());
        assert_eq!(quiet(&dir.path, &["src/util.ts", "--depth", "2"]), ["src/helper.test.ts"]);
        assert_eq!(quiet(&dir.path, &["src/util.ts"]), ["src/helper.test.ts"]);
    }

    #[test]
    fn zit_path_flag_answers_for_the_indexed_project_from_another_cwd() {
        let dir = fork_paths("affected-path-flag");
        let (status, out, err) = run(&["src/util.ts", "-p", dir.path.to_str().unwrap(), "--quiet"], Path::new("/"), "");
        assert_eq!((status, out.as_str(), err.as_str()), (0, "src/helper.test.ts\n", ""));
    }

    #[test]
    fn zit_go_test_convention() {
        let dir = conventions();
        assert_eq!(quiet(&dir.path, &["math.go"]), ["math_test.go"]);
    }

    #[test]
    fn zit_python_and_jvm_test_conventions() {
        let dir = conventions();
        assert_eq!(quiet(&dir.path, &["pkg/calc.py"]), ["pkg/test_calc.py"]);
        assert_eq!(quiet(&dir.path, &["src/main/kotlin/app/Calc.kt"]), ["src/test/kotlin/app/CalcTest.kt"]);
    }

    #[test]
    fn zit_google_cpp_unittest_convention() {
        let dir = conventions();
        assert_eq!(quiet(&dir.path, &["src/wire_format.h", "src/wire_format.cc"]), ["src/wire_format_unittest.cc"]);
    }

    #[test]
    fn zit_llvm_unittests_directory_convention() {
        let dir = conventions();
        assert_eq!(quiet(&dir.path, &["include/llvm/ADT/FoldingSet.h", "lib/Support/FoldingSet.cpp"]), ["unittests/ADT/FoldingSet.cpp"]);
    }

    #[test]
    fn zit_explicit_filter_overrides_conventions() {
        let dir = conventions();
        assert_eq!(quiet(&dir.path, &["math.go", "--filter", "*_test.go"]), ["math_test.go"]);
        assert!(quiet(&dir.path, &["math.go", "--filter", "*.spec.ts"]).is_empty());
    }

    #[test]
    fn zit_glob_starstar_matches_zero_directories() {
        let dir = globs();
        assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "tests/**/*.py"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
        assert_eq!(quiet(&dir.path, &["tests/test_math_utils.py", "--filter", "tests/**/*.py"]), ["tests/test_math_utils.py"]);
    }

    #[test]
    fn zit_glob_does_not_match_backup_suffix() {
        let dir = globs();
        assert!(quiet(&dir.path, &["tests/test_math_utils.py.bak", "--filter", "tests/*.py"]).is_empty());
    }

    #[test]
    fn zit_slash_globs_match_directory_boundaries_at_any_depth() {
        let dir = globs();
        assert_eq!(quiet(&dir.path, &["src/login.ts", "--filter", "e2e/*.spec.ts"]), ["apps/web/e2e/login.spec.ts", "e2e/login.spec.ts"]);
        assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "tests/*.py"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py"]);
    }

    #[test]
    fn zit_leading_slash_and_dot_slash_anchor_globs() {
        let dir = globs();
        for pattern in ["/tests/*.py", "./tests/*.py"] {
            assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", pattern]), ["tests/test_math_utils.py"]);
        }
        assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "/tests/**/*.py"]), ["tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
        assert_eq!(quiet(&dir.path, &["src/login.ts", "--filter", "/e2e/*.spec.ts"]), ["e2e/login.spec.ts"]);
    }

    #[test]
    fn zit_trailing_slash_selects_descendants() {
        let dir = globs();
        assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "tests/"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
    }

    #[test]
    fn zit_filename_patterns_custom_folders_and_dotfiles() {
        let dir = globs();
        assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "test_*.py"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
        assert_eq!(quiet(&dir.path, &["src/login.ts", "--filter", "*.spec.ts"]), ["apps/web/e2e/login.spec.ts", "e2e/login.spec.ts", "xe2e/login.spec.ts"]);
        assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "checks/*.py"]), ["checks/math_check.py"]);
        assert_eq!(quiet(&dir.path, &["tests/.hidden.py", "--filter", "tests/*.py"]), ["tests/.hidden.py"]);
    }

    #[test]
    fn zit_uninitialized_project_reports_error() {
        let dir = TempDir::new("affected-uninitialized");
        assert_eq!(run(&["src/a.ts"], &dir.path, ""), (1, String::new(), format!("{} CodeGraph not initialized in {}\n", ASCII_GLYPHS.err, dir.path.display())));
    }

    #[test]
    fn zit_no_files_is_informational_unless_quiet() {
        let dir = indexed("affected-empty", &[]);
        assert_eq!(run(&[], &dir.path, ""), (0, format!("{} No files provided. Use file arguments or --stdin.\n", ASCII_GLYPHS.info), String::new()));
        assert_eq!(run(&["--quiet"], &dir.path, ""), (0, String::new(), String::new()));
    }

    #[test]
    fn zit_stdin_is_trimmed_and_appended_after_positional_files() {
        let dir = indexed("affected-stdin", &[]);
        let (status, out, err) = run(&["src/first.ts", "--stdin", "--json"], &dir.path, "  ./src/second.ts  \n\n src/third.ts \r\n");
        assert_eq!((status, err.as_str()), (0, ""));
        assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap(), serde_json::json!({"changedFiles": ["src/first.ts", "src/second.ts", "src/third.ts"], "affectedTests": [], "totalDependentsTraversed": 0}));
    }

    #[test]
    fn zit_invalid_filter_reports_pattern_and_exits() {
        let dir = indexed("affected-invalid-filter", &[]);
        let (status, out, err) = run(&["src/a.ts", "--filter", "["], &dir.path, "");
        assert_eq!((status, out.as_str()), (1, ""));
        assert!(err.starts_with(&format!("{} Invalid --filter pattern \"[\": ", ASCII_GLYPHS.err)), "{err}");
        assert!(err.ends_with('\n'));
    }
}
