use super::route_name_in_expression::route_name_in_expression;

// Fork vue-router.ts:312-319; __tests__/vue-router.test.ts:106-110.
#[test]
fn zut_reads_literal_route_names_from_objects() {
    assert_eq!(route_name_in_expression("{ name: \"login\" }"), Some("login".into()));
    assert_eq!(route_name_in_expression("{ name: 'profile', params: { username } }"), Some("profile".into()));
}

#[test]
fn zut_path_and_string_destinations_have_no_route_name() {
    assert_eq!(route_name_in_expression("{ path: '/', query }"), None);
    assert_eq!(route_name_in_expression("'/login'"), None);
}
