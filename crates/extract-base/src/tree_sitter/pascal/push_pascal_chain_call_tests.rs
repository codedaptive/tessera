use super::pascal_probe_tests_support::{find, with_pascal};

#[test]
fn a_chain_records_no_reference() {
    let source = "program P;\nbegin\n  FPanel.Series.Clear(1);\nend.";
    let references = with_pascal(source, |ctx, root| {
        let call = find(root, "exprCall", 0);
        ctx.push_pascal_chain_call(find(root, "exprDot", 0), "args", call);
        ctx.result.unresolved_references.len()
    });
    assert_eq!(references, 0);
}
