use super::vue_route_table_of::vue_route_table_of;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

// Fork vue-router.ts:253-290.
#[test]
fn zut_table_reads_route_names_from_their_config_file() {
    let file = "src/router/index.ts";
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, "const routes = [{ name: 'login', path: '/login', component: Login }]");
    let route = node("route:src/router/index.ts:1:/login:vue", NodeKind::Route, "/login", "/login", file, Language::Typescript, 1);
    let table = vue_route_table_of(&[route], &ctx);
    assert_eq!(table.by_name[""]["login"].id, "route:src/router/index.ts:1:/login:vue");
    assert_eq!(table.routes.by_root.iter().count(), 1);
}
