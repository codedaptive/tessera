use super::nearest_codegraph_folder;
use ::shared::test_support::TempDir;

#[test]
fn zut_nearest_codegraph_folder_is_the_nearest_ancestor_with_the_index_file() {
    let tmp = TempDir::new("cli-nearest-codegraph-folder");
    for root in ["outer", "outer/inner"] {
        std::fs::create_dir_all(tmp.join(root).join(".codegraph")).unwrap();
        std::fs::write(tmp.join(root).join(".codegraph/tessera.db"), "").unwrap();
    }
    std::fs::create_dir_all(tmp.join("outer/state-only/.codegraph")).unwrap();
    std::fs::write(tmp.join("outer/state-only/.codegraph/builder.log"), "").unwrap();
    std::fs::create_dir_all(tmp.join("outer/inner/deep/er")).unwrap();
    std::fs::create_dir_all(tmp.join("outer/file-only")).unwrap();
    std::fs::write(tmp.join("outer/file-only/.codegraph"), "not a folder").unwrap();
    std::fs::create_dir_all(tmp.join("none")).unwrap();
    let rows = [
        ("outer/inner/deep/er", Some("outer/inner")),
        ("outer/inner", Some("outer/inner")),
        ("outer/inner/missing/tail", Some("outer/inner")),
        ("outer/inner/deep/../../file-only", Some("outer")),
        ("outer/file-only", Some("outer")),
        ("outer/state-only", Some("outer")),
        ("outer", Some("outer")),
    ];
    for (start, expected) in rows {
        assert_eq!(nearest_codegraph_folder(&tmp.join(start)), expected.map(|e| tmp.join(e)), "{start}");
    }
    let none = nearest_codegraph_folder(&tmp.join("none"));
    assert!(none.as_ref().is_none_or(|found| !found.starts_with(&tmp.path)), "{none:?}");
}
