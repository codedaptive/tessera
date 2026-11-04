use super::vapor_use_routes::vapor_use_routes;

#[test]
fn use_routes_accept_multiline_non_string_arguments_but_require_the_comma_before_use() {
    let source = "app.get(\n \"users\", User.parameter, \"edit\", use: UserController.edit)\nreq.get(foo.use: bar)\n";
    let found = vapor_use_routes(
        "routes.swift",
        source,
        source,
        &Default::default(),
        &Default::default(),
    );
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "GET /users/edit");
    assert_eq!(found.references[0].reference_name, "UserController@edit");
    assert_eq!(found.nodes[0].start_line, 1);
}
