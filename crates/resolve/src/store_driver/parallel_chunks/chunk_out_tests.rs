use super::chunk_out::ChunkOut;
use ::resolve_base::types::ResolutionStats;

#[test]
fn default_has_empty_vectors_and_default_stats() {
    assert_eq!(
        ChunkOut::default(),
        ChunkOut {
            resolved: vec![],
            unresolved: vec![],
            edges: vec![],
            type_member_edges: vec![],
            stats: ResolutionStats::default(),
        }
    );
}

#[test]
fn clone_preserves_populated_chunk() {
    let original = ChunkOut {
        stats: ResolutionStats {
            total: 3,
            resolved: 2,
            unresolved: 1,
            by_method: [("exact".to_string(), 2)].into_iter().collect(),
        },
        ..ChunkOut::default()
    };
    assert_eq!(original.clone(), original);
}
