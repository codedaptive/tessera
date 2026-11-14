use super::callee_name;
use super::test_support::with_first;

#[test]
fn a_select_head_is_named_in_full() {
    let source = "lib.getName stdenv";
    with_first(source, "apply_expression", |node| {
        assert_eq!(callee_name(node, source).as_deref(), Some("lib.getName"));
    });
}

#[test]
fn a_curried_chain_is_named_by_its_innermost_function() {
    let source = "f a b";
    with_first(source, "apply_expression", |node| {
        assert_eq!(callee_name(node, source).as_deref(), Some("f"));
    });
}

#[test]
fn a_lambda_head_has_no_name() {
    let source = "(x: x) 1";
    with_first(source, "apply_expression", |node| {
        assert_eq!(callee_name(node, source), None);
    });
}
