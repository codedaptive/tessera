use crate::shared::test_support::TempDir;
use crate::shared::Language;
use crate::tools::project::test_project::TestProject;

use super::nearest_index_root::nearest_index_root;

#[test]
fn walks_up_to_the_nearest_directory_with_an_index_file() {
    let project = TestProject::new("nearest", &[("a.rs", Language::Rust, 1)], false);
    let deep = project.root().join("src/deeper/missing.rs");
    assert_eq!(nearest_index_root(&deep).as_deref(), Some(project.root()));
    assert_eq!(
        nearest_index_root(project.root()).as_deref(),
        Some(project.root())
    );
}

#[test]
fn a_data_folder_without_the_index_file_is_no_index() {
    let dir = TempDir::new("nearest-none");
    std::fs::create_dir_all(dir.join(".codegraph")).unwrap();
    assert_eq!(nearest_index_root(&dir.join("src")), None);
}
