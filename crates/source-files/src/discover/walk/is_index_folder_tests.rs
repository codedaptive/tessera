use crate::discover::is_index_folder;

#[test]
fn skips_the_given_folder_and_always_the_codegraph_folders() {
    let rows = [
        (".codegraph", ".codegraph", true),
        (".codegraph-wsl", ".codegraph", true),
        (".idx", ".idx", true),
        (".idx", ".codegraph", false),
        (".codegraph", ".idx", true),
        ("codegraph", ".codegraph", false),
        (".codegraphx", ".codegraph", false),
        ("a/b", "a/b", false),
        ("a\\b", "a\\b", false),
        (".", ".", false),
        ("..", "..", false),
        ("", "", false),
    ];
    for (name, folder, expected) in rows {
        assert_eq!(is_index_folder(name, folder), expected, "name {name:?}, folder {folder:?}");
    }
}

#[test]
fn is_reachable_as_a_public_extract_item() {
    assert!(crate::is_index_folder(".idx", ".idx"));
    assert!(!crate::is_index_folder("src", ".codegraph"));
}
