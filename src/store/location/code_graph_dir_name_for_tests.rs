//! `code_graph_dir_name_for`: the fork's wsl-shared-index "data directory on a Windows drive" cases, with WSL
//! decided by the test.

use super::code_graph_dir_name_for::code_graph_dir_name_for;
use crate::store::test_dir::TestDir;

#[test]
fn gives_a_fresh_project_on_a_wsl_drive_its_own_codegraph_wsl() {
    let root = TestDir::new("dirname-fresh");
    assert_eq!(
        code_graph_dir_name_for(root.path(), None, || true),
        ".codegraph-wsl"
    );
}

#[test]
fn keeps_an_index_already_built_in_codegraph() {
    let root = TestDir::new("dirname-kept");
    std::fs::create_dir(root.join(".codegraph")).expect("mkdir");
    std::fs::write(root.join(".codegraph/codegraph.db"), b"").expect("write");
    assert_eq!(
        code_graph_dir_name_for(root.path(), None, || true),
        ".codegraph"
    );
}

#[test]
fn stays_on_codegraph_wsl_after_windows_builds_a_codegraph_beside_it() {
    let root = TestDir::new("dirname-stays");
    std::fs::create_dir(root.join(".codegraph-wsl")).expect("mkdir");
    std::fs::create_dir(root.join(".codegraph")).expect("mkdir");
    std::fs::write(root.join(".codegraph/codegraph.db"), b"").expect("write");
    assert_eq!(
        code_graph_dir_name_for(root.path(), None, || true),
        ".codegraph-wsl"
    );
}

#[test]
fn does_not_count_a_codegraph_with_no_database_as_an_index() {
    let root = TestDir::new("dirname-nodb");
    std::fs::create_dir(root.join(".codegraph")).expect("mkdir");
    assert_eq!(
        code_graph_dir_name_for(root.path(), None, || true),
        ".codegraph-wsl"
    );
}

#[test]
fn lets_codegraph_dir_decide_without_asking_about_wsl() {
    let root = TestDir::new("dirname-env");
    let asked = |name| code_graph_dir_name_for(root.path(), Some(name), || panic!("WSL was asked"));
    assert_eq!(asked(".codegraph-custom"), ".codegraph-custom");
    assert_eq!(asked(".codegraph"), ".codegraph");
}

#[test]
fn keeps_codegraph_off_a_windows_drive() {
    let root = TestDir::new("dirname-off");
    assert_eq!(
        code_graph_dir_name_for(root.path(), None, || false),
        ".codegraph"
    );
}
