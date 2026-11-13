use super::pascal_probe_tests_support::with_pascal;
use super::PascalRead;
use crate::markup::bare_ref;
use ::shared::EdgeKind;

// The flush passes nothing on: the references are as the walk left them.
#[test]
fn the_flush_adds_no_reference() {
    let (before, after) = with_pascal("program P;\nbegin\nend.", |ctx, _| {
        ctx.result.unresolved_references.push(bare_ref("file:Test.pas", "Work".into(), EdgeKind::Calls, 1, 0));
        let reference = bare_ref("file:Test.pas", "{read}.Ready".into(), EdgeKind::References, 2, 0);
        ctx.pascal.reads.push(PascalRead { reference, scope: String::new(), name: "ready".into() });
        let before = ctx.result.unresolved_references.clone();
        ctx.flush_pascal_reads();
        (before, ctx.result.unresolved_references.clone())
    });
    assert_eq!(after, before);
    assert_eq!(after.len(), 1);
}
