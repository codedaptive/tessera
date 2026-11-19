use super::parse_vue_path_object::parse_vue_path_object;
use crate::frameworks::HrefLiteral;

// Fork vue-router.ts:321-328.
#[test]
fn zut_path_object_returns_a_literal_without_query_or_hash() {
    assert_eq!(parse_vue_path_object("{ path: '/admin/users?tab=1#top', query: { a: 1 } }"), Some(HrefLiteral { path: "/admin/users".into(), display: "/admin/users?tab=1#top".into(), alternates: vec![] }));
}

#[test]
fn zut_name_and_plain_string_are_not_path_objects() {
    assert_eq!(parse_vue_path_object("{ name: 'login' }"), None);
    assert_eq!(parse_vue_path_object("'/login'"), None);
}
