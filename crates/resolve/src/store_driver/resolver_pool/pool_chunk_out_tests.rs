use super::ChunkOut;

#[test]
fn default_chunk_out_has_no_results_or_edges() {
    let out = ChunkOut::default();
    assert!(out.resolved.is_empty());
    assert!(out.unresolved.is_empty());
    assert_eq!(out.stats.total, 0);
    assert_eq!(out.stats.resolved, 0);
    assert_eq!(out.stats.unresolved, 0);
    assert!(out.stats.by_method.is_empty());
    assert!(out.edges.is_empty());
    assert!(out.type_member_edges.is_empty());
}
