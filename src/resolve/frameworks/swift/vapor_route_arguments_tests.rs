use super::vapor_route_arguments::vapor_route_arguments;

#[test]
fn on_arguments_drop_labeled_strings_but_use_arguments_take_every_literal() {
    let args = "\"users\", User.parameter, body: .collect(maxSize: \"1mb\"), \"edit\", ";
    assert_eq!(vapor_route_arguments("/api", args, true), "/api/users/edit");
    assert_eq!(
        vapor_route_arguments("/api", args, false),
        "/api/users/1mb/edit"
    );
    assert_eq!(vapor_route_arguments("", "", false), "");
}
