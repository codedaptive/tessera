//! An explicit folder selects the parent directory of the database.

use super::{code_graph_dir_in, database_path_in};
use std::path::Path;

#[test]
fn selects_the_requested_directory() {
    let root = Path::new("/projects/app");
    let dir = code_graph_dir_in(root, Some("idx"));
    assert_eq!(dir, Path::new("/projects/app/idx"));
    assert_eq!(
        Some(dir.as_path()),
        database_path_in(root, Some("idx")).parent()
    );
}
