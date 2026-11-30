mod integration {
    use super::super::orphans_command::orphans_command;
    use ::index::{build_project_index, IndexOptions};
    use ::shared::test_repo::git;
    use ::store::location::database_path;
    use cli_support::ASCII_GLYPHS;
    use shared::{test_support::TempDir, PROGRAM_NAME};
    use std::path::Path;
    use std::time::Duration;

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = orphans_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    const UTIL: &str = "export function helper(): number {\n  return 1;\n}\n";
    const A: &str = "import { helper } from './util';\n\nexport function useA(): number {\n  return helper();\n}\n";

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Fork __tests__/extensions/queries/orphans-extension.test.ts:53-73 at 4fdda779: C1 (tagged) holds `helper` in
    /// src/util.ts, called from src/a.ts; C2 appends the uncalled `lonelyNew` to src/util.ts; then a real index.
    fn fixture(label: &str) -> TempDir {
        let tmp = TempDir::new(label);
        let root = tmp.path.as_path();
        git(root, &["init", "-q"]);
        write(root, "src/util.ts", UTIL);
        write(root, "src/a.ts", A);
        git(root, &["add", "-A"]);
        git(root, &["commit", "-q", "-m", "C1"]);
        git(root, &["tag", "C1"]);
        write(root, "src/util.ts", &format!("{UTIL}\nexport function lonelyNew(): number {{\n  return 5;\n}}\n"));
        git(root, &["commit", "-q", "-am", "C2: add lonelyNew"]);
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        tmp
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

    // Fork orphans-extension.test.ts:228-233.
    #[test]
    fn zit_missing_base_names_base_option_on_stderr() {
        let p = fixture("cli-orphans-no-base");
        let repo = p.path.to_str().unwrap();
        let (code, out, err) = run(&["-p", repo], Path::new("/"));
        assert_eq!((code, out.as_str(), err.as_str()), (1, "", "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n"));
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
        let expected = format!("✗ no CodeGraph index at {} — run `{PROGRAM_NAME} init` first\n", p.path.display());
        assert_eq!(run(&["--base", "C1", "-p", dir], &p.path), (1, String::new(), expected));
    }
}
