use super::{RootedRouteTable, RouteTable};

// Fork frameworks/expo-router.ts:543-548: a new rooted table has no app roots.
#[test]
fn zut_default_rooted_table_has_no_roots() {
    assert!(RootedRouteTable::default().by_root.is_empty());
}

// Fork frameworks/expo-router.ts:547: a copy keeps the roots in the order they were added.
#[test]
fn zut_clone_keeps_roots_in_insertion_order() {
    let mut table = RootedRouteTable::default();
    table.by_root.insert("apps/web/".into(), RouteTable::default());
    table.by_root.insert("".into(), RouteTable::default());
    let copy = table.clone();
    assert_eq!(copy.by_root.iter().map(|(root, _)| root).collect::<Vec<_>>(), ["apps/web/", ""]);
}
