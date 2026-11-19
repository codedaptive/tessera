use super::{route_walk::RouteWalk, vue_layout::VueLayout};
use std::collections::HashSet;

// Fork vue-router.ts:159-173.
#[test]
fn zut_empty_child_path_claims_parent_address_and_inherits_layout() {
    let source = "children: [{ path: '', component: Home }]";
    let mut walk = RouteWalk { safe: source, out: vec![], seen: HashSet::new() };
    let layouts = [VueLayout { component: "Layout".into(), spec: None }];
    assert!(walk.visit_children(0, "/admin", &layouts, 0));
    assert_eq!(walk.out.len(), 1);
    assert_eq!(walk.out[0].path, "/admin");
    assert_eq!(walk.out[0].layouts[0].component, "Layout");
}

#[test]
fn zut_missing_children_array_does_not_claim_an_address() {
    let mut walk = RouteWalk { safe: "children: nope", out: vec![], seen: HashSet::new() };
    assert!(!walk.visit_children(0, "/admin", &[], 0));
    assert!(walk.out.is_empty());
}
