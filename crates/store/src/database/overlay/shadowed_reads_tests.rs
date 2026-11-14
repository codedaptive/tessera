use std::collections::{BTreeSet, HashSet};

use shared::EdgeKind;

use super::shadowed_reads::ShadowedReads;
use crate::database::test_store::{edge, node, reference};
use crate::{EdgeKey, ReferenceKey};

fn shadow() -> ShadowedReads {
    let overridden_edge = EdgeKey::from(&edge("x", "y", EdgeKind::Calls, Some(3)));
    let overridden_reference = ReferenceKey::from(&reference("x", "name", "x.ts"));
    ShadowedReads::new(
        BTreeSet::from(["gone.ts".to_string()]),
        vec![node("gone", "gone", "gone.ts", 1)],
        HashSet::from([overridden_edge]),
        HashSet::from([overridden_reference]),
    )
}

#[test]
fn hides_shadowed_paths_and_their_nodes() {
    let shadow = shadow();
    assert!(shadow.hides_path("gone.ts"));
    assert!(!shadow.hides_path("x.ts"));
    assert!(shadow.hides_node("gone"));
    assert!(!shadow.hides_node("x"));
}

#[test]
fn hides_edges_at_either_hidden_endpoint_or_with_an_overridden_key() {
    let shadow = shadow();
    assert!(shadow.hides_edge(&edge("gone", "x", EdgeKind::Calls, None)));
    assert!(shadow.hides_edge(&edge("x", "gone", EdgeKind::Calls, None)));
    assert!(shadow.hides_edge(&edge("x", "y", EdgeKind::Calls, Some(3))));
    assert!(!shadow.hides_edge(&edge("x", "y", EdgeKind::Calls, Some(4))));
    assert!(!shadow.hides_edge(&edge("x", "y", EdgeKind::References, Some(3))));
}

#[test]
fn hides_references_from_hidden_nodes_or_with_an_overridden_key() {
    let shadow = shadow();
    assert!(shadow.hides_reference(&reference("gone", "any", "gone.ts")));
    assert!(shadow.hides_reference(&reference("x", "name", "x.ts")));
    assert!(!shadow.hides_reference(&reference("x", "other", "x.ts")));
    let mut moved = reference("x", "name", "x.ts");
    moved.line = 9;
    assert!(!shadow.hides_reference(&moved));
}
