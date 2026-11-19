use super::vue_route_entry::VueRouteEntry;

// Fork vue-router.ts:75-87.
#[test]
fn zut_route_entry_equality_includes_its_line() {
    let entry = VueRouteEntry { path: "/".into(), name: Some("home".into()), component: Some("Home".into()), spec: None, layouts: vec![], line: 6 };
    let mut other = entry.clone();
    assert_eq!(entry, other);
    other.line = 7;
    assert_ne!(entry, other);
}
