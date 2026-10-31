use super::read_index_identity;
use super::test_project::project;

#[test]
fn reads_the_folder_and_database_identities_and_the_link_count() {
    let (tmp, root) = project("index-id", "p");
    let id = read_index_identity(&root).unwrap();
    assert_ne!(id.dir_id, id.db_id);
    assert_eq!(id.db_links, 1);
    std::fs::hard_link(
        root.join(".codegraph/codegraph.db"),
        tmp.join("second-name"),
    )
    .unwrap();
    assert_eq!(read_index_identity(&root).unwrap().db_links, 2);
    std::fs::remove_file(root.join(".codegraph/codegraph.db")).unwrap();
    assert_eq!(read_index_identity(&root), None);
}
