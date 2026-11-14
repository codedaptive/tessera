use super::{add_route_to, test_support::route, RouteTable};

// Fork frameworks/expo-router.ts:604-609,627-628: a new table has no exact and no dynamic routes.
#[test]
fn zut_default_table_is_empty() {
    let table = RouteTable::default();
    assert!(table.exact.is_empty());
    assert!(table.dynamic.is_empty());
}

// Fork frameworks/expo-router.ts:604-609: a copy keeps both the exact and the dynamic routes.
#[test]
fn zut_clone_keeps_exact_and_dynamic_routes() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/article/:slug", route("article"));
    let copy = table.clone();
    assert_eq!(copy.exact.get("/article/:slug").unwrap().id, "article");
    assert_eq!(copy.dynamic[0].node.id, "article");
}
