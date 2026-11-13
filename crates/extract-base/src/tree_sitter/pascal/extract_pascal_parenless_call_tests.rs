use super::pascal_probe_tests_support::{find, with_pascal};

#[test]
fn a_parenless_call_records_no_reference() {
    let source = "program P;\nbegin\n  Obj.Free;\nend.";
    let references = with_pascal(source, |ctx, root| {
        ctx.extract_pascal_parenless_call(find(root, "exprDot", 0));
        ctx.result.unresolved_references.len()
    });
    assert_eq!(references, 0);
}
