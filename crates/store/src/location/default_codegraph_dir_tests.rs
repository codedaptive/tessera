//! The `DEFAULT_CODEGRAPH_DIR` alias equals `DEFAULT_INDEX_DIR` through the location bridge.

#[test]
fn the_alias_equals_the_default_index_dir() {
    assert_eq!(
        crate::location::DEFAULT_CODEGRAPH_DIR,
        crate::location::DEFAULT_INDEX_DIR
    );
}
