use super::pascal_probe_tests_support::{find, with_pascal};

#[test]
fn no_statement_is_taken_for_a_header_name() {
    let source = "program P;\nbegin\n  TFoo.Bar;\nend.";
    assert!(!with_pascal(source, |ctx, root| ctx.is_pascal_header_name(find(root, "exprDot", 0))));
}
