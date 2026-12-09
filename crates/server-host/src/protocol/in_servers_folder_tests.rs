//! Tests of `in_servers_folder`. The server's own folder is `.codegraph` only while this process has no
//! `CODEGRAPH_DIR` (the test never sets it: the env is shared by every test thread), so the rows are asserted only
//! then.

use super::in_servers_folder::in_servers_folder;
use std::path::Path;

#[test]
fn in_servers_folder_is_true_only_for_the_default_folder() {
    if std::env::var_os("CODEGRAPH_DIR").is_some() {
        return;
    }
    let root = Path::new("/r");
    let rows = [(None, true), (Some(".codegraph"), true), (Some(".custom"), false)];
    for (folder, expected) in rows {
        assert_eq!(in_servers_folder(root, folder), expected, "{folder:?}");
    }
}
