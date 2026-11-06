use super::vapor_receiver_types::vapor_receiver_types;

#[test]
fn explicit_receiver_types_precede_constructor_types() {
    let receivers = vapor_receiver_types("let todos = TodoController()\nvar users: UserController = API.UserController()\nlet Upper = UpperController()");
    assert_eq!(
        receivers.get("todos").map(String::as_str),
        Some("TodoController")
    );
    assert_eq!(
        receivers.get("users").map(String::as_str),
        Some("UserController")
    );
    assert!(!receivers.contains_key("Upper"));
}
