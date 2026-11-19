use super::vue_route_table::VueRouteTable;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork vue-router.ts:224-230.
#[test]
fn zut_default_table_is_empty_and_clone_owns_its_name_map() {
    let mut table = VueRouteTable::default();
    assert!(table.routes.by_root.iter().next().is_none());
    assert!(table.by_name.is_empty());
    table.by_name.entry("".into()).or_default().insert("home".into(), node("home", NodeKind::Route, "/", "/", "src/router.ts", Language::Typescript, 1));
    let mut copy = table.clone();
    copy.by_name.get_mut("").unwrap().clear();
    assert_eq!(table.by_name[""]["home"].id, "home");
    assert!(copy.by_name[""].is_empty());
}
