#[test]
fn index_state_value_is_reachable_from_the_crate_root() {
    assert_eq!(index::index_state_value(index::IndexState::Indexing), "indexing");
    assert_eq!(index::index_state_value(index::IndexState::Complete), "complete");
    assert_eq!(index::index_state_value(index::IndexState::Partial), "partial");
    assert_eq!(index::index_state_value(index::IndexState::Failed), "failed");
}
