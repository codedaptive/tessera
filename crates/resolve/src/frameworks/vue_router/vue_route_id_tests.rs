use super::vue_route_id::vue_route_id;

// Fork vue-router.ts:215-218.
#[test]
fn zut_route_id_includes_file_line_path_and_vue_marker() {
    assert_eq!(vue_route_id("src/router/index.ts", 14, "/admin/users"), "route:src/router/index.ts:14:/admin/users:vue");
}

// Fork vue-router.ts:216-217: the same-line, same-path id limit is kept by ruling.
#[test]
fn zut_same_line_same_path_declarations_have_the_same_id() {
    let first = vue_route_id("src/router.ts", 1, "/same");
    let second = vue_route_id("src/router.ts", 1, "/same");
    assert_eq!(first, "route:src/router.ts:1:/same:vue");
    assert_eq!(second, "route:src/router.ts:1:/same:vue");
}
