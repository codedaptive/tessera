use super::copy_in_applies;
use std::path::Path;

// The state dir does not exist, so the root is unregistered; the call reads no files.
#[test]
fn copy_in_applies_to_an_unregistered_root() {
    assert!(copy_in_applies(Path::new("/nonexistent/tessera-state"), Path::new("/nonexistent/root")));
}
