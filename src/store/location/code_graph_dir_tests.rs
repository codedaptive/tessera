//! The public directory path uses the same live naming policy as the database path.

use super::{code_graph_dir, database_path};
use crate::store::test_dir::TestDir;

#[test]
fn shares_the_existing_database_paths_directory_without_creating_it() {
    let root = TestDir::new("directory-path");
    let actual = code_graph_dir(root.path());
    assert_eq!(Some(actual.as_path()), database_path(root.path()).parent());
    assert!(!actual.exists());
}
