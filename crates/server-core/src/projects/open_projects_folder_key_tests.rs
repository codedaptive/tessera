use super::open_projects_folder_key::folder_key;
use std::path::Path;

/// The expectations hold with `CODEGRAPH_DIR` unset in the test process, so the server's own folder is
/// `.codegraph` on a root that is not on a Windows drive under WSL. No test in this crate sets it; a run with it
/// set in the environment is a fixture problem, not a code one.
#[test]
fn a_request_folder_keys_none_only_when_it_names_the_servers_own_folder() {
    let root = Path::new("/tmp/folder-key-root");
    let rows: [(Option<&str>, Option<&str>); 6] = [
        (None, None),
        (Some(""), None),
        (Some("   "), None),
        (Some(".codegraph"), None),
        (Some(".codegraph-x"), Some(".codegraph-x")),
        (Some("../escape"), None),
    ];
    for (folder, expected) in rows {
        assert_eq!(folder_key(root, folder).as_deref(), expected, "folder {folder:?}");
    }
}
