use super::pascal_probe_tests_support::{find, with_pascal};

#[test]
fn a_bare_name_or_member_read_records_nothing() {
    let source = "program P;\nbegin\n  X := Ready + A.B;\nend.";
    let (references, reads) = with_pascal(source, |ctx, root| {
        let assignment = find(root, "assignment", 0);
        ctx.extract_pascal_parenless_name(find(root, "identifier", 2), Some(assignment));
        ctx.extract_pascal_parenless_name(find(root, "exprDot", 0), None);
        (ctx.result.unresolved_references.len(), ctx.pascal.reads.len())
    });
    assert_eq!((references, reads), (0, 0));
}
