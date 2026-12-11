//! The `code_graph_dir_in` alias gives the same answer as `index_dir_in`.

use super::{code_graph_dir_in, index_dir_in};
use std::path::Path;

#[test]
fn matches_index_dir_in() {
    let root = Path::new("/projects/app");
    for folder in [None, Some("idx"), Some(".ccting-wsl")] {
        assert_eq!(
            code_graph_dir_in(root, folder),
            index_dir_in(root, folder),
            "{folder:?}"
        );
    }
}
