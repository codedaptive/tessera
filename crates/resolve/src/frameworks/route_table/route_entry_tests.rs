use super::{test_support::route, RouteEntry};

// Fork frameworks/expo-router.ts:599-602: a route entry is its node and its path segments.
#[test]
fn zut_clone_keeps_node_and_segments() {
    let entry = RouteEntry { node: route("article"), segs: vec!["article".into(), ":slug".into()] };
    let copy = entry.clone();
    assert_eq!(copy.node.id, "article");
    assert_eq!(copy.segs, ["article", ":slug"]);
}
