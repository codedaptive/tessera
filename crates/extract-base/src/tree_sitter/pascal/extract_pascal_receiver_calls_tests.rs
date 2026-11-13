use super::pascal_probe_tests_support::{find, with_pascal};

#[test]
fn the_calls_in_a_receiver_record_no_reference() {
    let source = "program P;\nbegin\n  X := A(1).B.C;\nend.";
    let references = with_pascal(source, |ctx, root| {
        let outer = find(root, "exprDot", 0);
        ctx.extract_pascal_receiver_calls(outer.named_child(0), true);
        ctx.extract_pascal_receiver_calls(None, false);
        ctx.result.unresolved_references.len()
    });
    assert_eq!(references, 0);
}
