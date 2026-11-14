use super::fallback_receive_name;
use super::test_support::with_first;

#[test]
fn receive_is_named_by_its_keyword() {
    let source = "contract C { receive() external payable {} }";
    assert_eq!(with_first(source, "fallback_receive_definition", |n| fallback_receive_name(n, source)), "receive");
}

#[test]
fn fallback_is_named_by_its_keyword() {
    let source = "contract C { fallback() external {} }";
    assert_eq!(with_first(source, "fallback_receive_definition", |n| fallback_receive_name(n, source)), "fallback");
}

#[test]
fn a_node_with_neither_keyword_is_named_fallback() {
    let source = "contract C { function g() public {} }";
    assert_eq!(with_first(source, "function_definition", |n| fallback_receive_name(n, source)), "fallback");
}
