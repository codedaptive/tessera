use super::is_scope_file::is_scope_file;

#[test]
fn scope_files_by_name() {
    // (path, a scope file for ".codegraph", for "cg-alt")
    let rows = [
        (".git/info/exclude", true, true),
        ("codegraph.json", true, true),
        (".gitignore", true, true),
        ("src/nested/.gitignore", true, true),
        ("cg-alt/.gitignore", true, false),
        ("src/a.rs", false, false),
        ("codegraph.json.bak", false, false),
        ("a/codegraph.json", false, false),
        (".gitignore.orig", false, false),
        ("x.gitignore", false, false),
        (".codegraph/.gitignore", false, false),
        (".codegraph-win/.gitignore", false, false),
    ];
    for (rel, default, alt) in rows {
        assert_eq!(is_scope_file(rel, ".codegraph"), default, "{rel} under .codegraph");
        assert_eq!(is_scope_file(rel, "cg-alt"), alt, "{rel} under cg-alt");
    }
}
