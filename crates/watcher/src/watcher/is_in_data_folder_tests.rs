use super::is_in_data_folder::is_in_data_folder;

#[test]
fn data_folder_component_at_any_depth() {
    // bridge until 0.2.0 publishes: source-files learns .ccting and .ccting-* in the same batch.
    let knows_ccting = ::source_files::is_index_folder(".ccting-wsl", "cg-alt");
    // (path, in the data folder for ".ccting", for "cg-alt")
    let rows = vec![
        (".ccting/.gitignore", true, knows_ccting),
        (".ccting/ccting.db", true, knows_ccting),
        (".ccting/x", true, knows_ccting),
        (".ccting-wsl/x", knows_ccting, knows_ccting),
        ("a/.ccting-wsl/x", knows_ccting, knows_ccting),
        (".ccting-win", knows_ccting, knows_ccting),
        (".codegraph/x", true, true),
        (".codegraph-wsl/x", true, true),
        ("cg-alt/x.rs", false, true),
        ("sub/cg-alt/x.rs", false, true),
        ("src/cg-alt.rs", false, false),
        ("src/a.rs", false, false),
        (".gitignore", false, false),
        ("ccting/x.rs", false, false),
        (".cctingx/a", false, false),
        (".git/index", false, false),
    ];
    for (rel, default, alt) in rows {
        assert_eq!(is_in_data_folder(rel, ".ccting"), default, "{rel} under .ccting");
        assert_eq!(is_in_data_folder(rel, "cg-alt"), alt, "{rel} under cg-alt");
    }
}
