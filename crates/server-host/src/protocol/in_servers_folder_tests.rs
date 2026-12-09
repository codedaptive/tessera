//! Tests of `in_servers_folder`, with this process's `CODEGRAPH_DIR` unset, so the server's own folder is `.codegraph`.

use super::in_servers_folder::in_servers_folder;
use super::session_builder_support_tests::assert_no_codegraph_dir;
use std::path::Path;

#[test]
fn in_servers_folder_is_true_only_for_the_default_folder() {
    assert_no_codegraph_dir();
    let root = Path::new("/r");
    let rows = [(None, true), (Some(".codegraph"), true), (Some(".custom"), false)];
    for (folder, expected) in rows {
        assert_eq!(in_servers_folder(root, folder), expected, "{folder:?}");
    }
}
