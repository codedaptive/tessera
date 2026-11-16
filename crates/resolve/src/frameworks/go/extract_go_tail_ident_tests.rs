use super::extract_go_tail_ident::extract_go_tail_ident;

// Fork go.ts:181-185.
#[test]
fn zut_tail_identifier_from_qualified_expression() {
    assert_eq!(extract_go_tail_ident("pkg.Sub.handler"), Some("handler".to_string()));
}

// Fork go.ts:183-185.
#[test]
fn zut_whitespace_and_one_empty_call_are_removed() {
    assert_eq!(extract_go_tail_ident("  pkg . Sub . handler ( ) \n"), Some("handler".to_string()));
    assert_eq!(extract_go_tail_ident("h()"), Some("h".to_string()));
}

// Fork go.ts:183-185.
#[test]
fn zut_tail_must_be_ascii_identifier_at_a_segment_boundary() {
    for expr in ["", "123", "pkg.9handler", "handler(arg)", "pkg.handler()()", "éhandler", "pkg."] {
        assert_eq!(extract_go_tail_ident(expr), None, "{expr}");
    }
    assert_eq!(extract_go_tail_ident("pkg._h9"), Some("_h9".to_string()));
}
