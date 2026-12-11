//! The `code_graph_dir` alias gives the same answer as `index_dir`.

use super::{code_graph_dir, database_path, index_dir};
use crate::test_dir::TestDir;

#[test]
fn matches_index_dir() {
    let root = TestDir::new("directory-alias");
    let alias = code_graph_dir(root.path());
    assert_eq!(alias, index_dir(root.path()));
    assert_eq!(Some(alias.as_path()), database_path(root.path()).parent());
}
