use crate::extract::discover::is_codegraph_data_dir;

#[test]
fn matches_the_index_folder_and_its_siblings() {
    assert!(is_codegraph_data_dir(".codegraph"));
    assert!(is_codegraph_data_dir(".codegraph-wsl"));
    assert!(!is_codegraph_data_dir("codegraph"));
    assert!(!is_codegraph_data_dir(".codegraphx"));
}

#[test]
fn is_reachable_as_a_public_extract_item() {
    assert!(crate::extract::is_codegraph_data_dir(".codegraph"));
    assert!(crate::extract::is_codegraph_data_dir(".codegraph-wsl"));
    assert!(!crate::extract::is_codegraph_data_dir("src"));
}
