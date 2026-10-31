//! `database_path`: the index file under the project's data directory.

use std::path::Path;

use super::database_path;

#[test]
fn is_codegraph_db_in_the_data_directory() {
    let path = database_path(Path::new("/projects/app"));
    assert_eq!(
        path.file_name().and_then(|n| n.to_str()),
        Some("tessera.db")
    );
    assert!(path.starts_with("/projects/app"));
    // The default directory, when this process has no override (the env is not changed here: tests run in parallel).
    if std::env::var_os("CODEGRAPH_DIR").is_none() {
        assert_eq!(path, Path::new("/projects/app/.codegraph/tessera.db"));
    }
}
