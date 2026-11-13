use super::pascal_probe_tests_support::{find, with_pascal};

#[test]
fn a_receivers_call_records_no_reference() {
    let source = "program P;\nbegin\n  X := A(1).B;\nend.";
    let references = with_pascal(source, |ctx, root| {
        ctx.extract_pascal_receiver_call(find(root, "exprCall", 0), false);
        ctx.result.unresolved_references.len()
    });
    assert_eq!(references, 0);
}
