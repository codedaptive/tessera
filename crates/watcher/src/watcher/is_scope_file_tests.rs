use super::is_scope_file::is_scope_file;

#[test]
fn scope_files_by_name() {
    let rows = [
        (".git/info/exclude", true),
        ("codegraph.json", true),
        (".gitignore", true),
        ("src/nested/.gitignore", true),
        ("src/a.rs", false),
        ("codegraph.json.bak", false),
        ("a/codegraph.json", false),
        (".gitignore.orig", false),
        ("x.gitignore", false),
    ];
    for (rel, expected) in rows {
        assert_eq!(is_scope_file(rel), expected, "{rel}");
    }
}
