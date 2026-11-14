use std::collections::{BTreeSet, HashSet};

use shared::EdgeKind;

use super::merged_edges::merged_edges;
use super::shadowed_reads::ShadowedReads;
use crate::database::test_store::{edge, node};
use crate::EdgeKey;

fn shadow() -> ShadowedReads {
    ShadowedReads::new(
        BTreeSet::from(["gone.ts".to_string()]),
        vec![node("gone", "gone", "gone.ts", 1)],
        HashSet::from([EdgeKey::from(&edge("a", "b", EdgeKind::Calls, Some(1)))]),
        HashSet::new(),
    )
}

#[test]
fn drops_hidden_base_edges_and_keeps_both_layers_in_order() {
    let base = vec![
        edge("a", "b", EdgeKind::Calls, Some(1)),
        edge("gone", "b", EdgeKind::Calls, Some(2)),
        edge("b", "a", EdgeKind::Calls, Some(3)),
    ];
    let overlay = vec![edge("n", "a", EdgeKind::Calls, Some(4)), edge("n", "b", EdgeKind::Calls, Some(5))];
    let merged = merged_edges(&shadow(), base, overlay);
    let lines: Vec<_> = merged.iter().map(|e| e.line).collect();
    assert_eq!(lines, [Some(3), Some(4), Some(5)]);
}

#[test]
fn an_edge_both_layers_hold_answers_once_as_the_base_edge() {
    let mut base_edge = edge("b", "a", EdgeKind::Calls, Some(3));
    base_edge.metadata = Some(serde_json::Map::new());
    let merged = merged_edges(&shadow(), vec![base_edge.clone()], vec![edge("b", "a", EdgeKind::Calls, Some(3))]);
    assert_eq!(merged, [base_edge]);
}

#[test]
fn an_overlay_edge_with_an_overridden_key_still_answers() {
    let overlay = vec![edge("a", "b", EdgeKind::Calls, Some(1))];
    let merged = merged_edges(&shadow(), vec![edge("a", "b", EdgeKind::Calls, Some(1))], overlay.clone());
    assert_eq!(merged, overlay);
}
