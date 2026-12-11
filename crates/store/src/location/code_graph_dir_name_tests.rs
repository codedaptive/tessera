//! The `code_graph_dir_name` alias gives the same answer as `index_dir_name`.

use super::{code_graph_dir_name, index_dir_name};

#[test]
fn matches_index_dir_name() {
    assert_eq!(code_graph_dir_name(), index_dir_name());
}
