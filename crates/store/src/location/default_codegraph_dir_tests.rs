//! The default directory name is available through the location bridge.

#[test]
fn the_public_default_is_codegraph() {
    let default: &str = crate::store::location::DEFAULT_CODEGRAPH_DIR;
    assert_eq!(default, ".codegraph");
}
