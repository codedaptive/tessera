use std::path::{Path, PathBuf};

use ::store::StoreError;

use super::database_open_error::database_open_error;

#[test]
fn zut_database_open_error_names_the_path_and_the_store_reason() {
    for (name, path, err, expected) in [
        (
            "no-index",
            "/work/base/.codegraph/codegraph.db",
            StoreError::NoIndex {
                path: PathBuf::from("/work/base/.codegraph/codegraph.db"),
            },
            "Could not open the CodeGraph database at /work/base/.codegraph/codegraph.db: \
             no index at /work/base/.codegraph/codegraph.db.",
        ),
        (
            "not-an-overlay",
            "/work/overlay/.codegraph/codegraph.db",
            StoreError::NotAnOverlay {
                path: PathBuf::from("/work/overlay/.codegraph/codegraph.db"),
            },
            "Could not open the CodeGraph database at /work/overlay/.codegraph/codegraph.db: \
             the index at /work/overlay/.codegraph/codegraph.db is not an overlay.",
        ),
    ] {
        assert_eq!(
            database_open_error(Path::new(path), err),
            expected,
            "{name}"
        );
    }
}
