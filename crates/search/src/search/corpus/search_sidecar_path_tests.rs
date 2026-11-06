use std::path::Path;

use super::search_sidecar_path;
use crate::store::location::DATABASE_FILENAME;

#[test]
fn the_sidecar_sits_beside_the_index() {
    let db = Path::new("/data/project/.codegraph").join(DATABASE_FILENAME);
    assert_eq!(
        search_sidecar_path(&db),
        Path::new("/data/project/.codegraph/tessera-search.db")
    );
}

#[test]
fn a_bare_file_name_gives_a_bare_sidecar_name() {
    assert_eq!(
        search_sidecar_path(Path::new("tessera.db")),
        Path::new("tessera-search.db")
    );
}
