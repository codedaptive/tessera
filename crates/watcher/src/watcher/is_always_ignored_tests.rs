use super::is_always_ignored::is_always_ignored;

#[test]
fn git_and_data_folders_at_any_depth() {
    // (path, ignored for ".codegraph", for "cg-alt")
    let rows = [
        (".git", true, true),
        (".git/index", true, true),
        ("sub/.git/HEAD", true, true),
        (".codegraph/tessera.db", true, true),
        (".codegraph-wsl/x", true, true),
        ("a/.codegraph-wsl/x", true, true),
        (".codegraph-win", true, true),
        ("cg-alt/x.rs", false, true),
        ("src/cg-alt.rs", false, false),
        ("src/a.rs", false, false),
        (".gitignore", false, false),
        (".github/workflows/ci.yml", false, false),
        ("codegraph/x.rs", false, false),
        (".codegraphx/a", false, false),
    ];
    for (rel, default, alt) in rows {
        assert_eq!(is_always_ignored(rel, ".codegraph"), default, "{rel} under .codegraph");
        assert_eq!(is_always_ignored(rel, "cg-alt"), alt, "{rel} under cg-alt");
    }
}
