use super::is_in_data_folder::is_in_data_folder;

#[test]
fn data_folder_component_at_any_depth() {
    // (path, in the data folder for ".codegraph", for "cg-alt")
    let rows = [
        (".codegraph/.gitignore", true, true),
        (".codegraph/tessera.db", true, true),
        (".codegraph/x", true, true),
        (".codegraph-wsl/x", true, true),
        ("a/.codegraph-wsl/x", true, true),
        (".codegraph-win", true, true),
        ("cg-alt/x.rs", false, true),
        ("sub/cg-alt/x.rs", false, true),
        ("src/cg-alt.rs", false, false),
        ("src/a.rs", false, false),
        (".gitignore", false, false),
        ("codegraph/x.rs", false, false),
        (".codegraphx/a", false, false),
        (".git/index", false, false),
    ];
    for (rel, default, alt) in rows {
        assert_eq!(is_in_data_folder(rel, ".codegraph"), default, "{rel} under .codegraph");
        assert_eq!(is_in_data_folder(rel, "cg-alt"), alt, "{rel} under cg-alt");
    }
}
