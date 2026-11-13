use super::pascal_probe_tests_support::{find, with_pascal};
use super::PascalScope;

// No name is learned: an assignment and an `Inc` leave `assigned` empty.
#[test]
fn an_assignment_or_inc_learns_no_variable() {
    let source = "program P;\nbegin\n  Run := 0;\n  Inc(Count);\nend.";
    let assigned = with_pascal(source, |ctx, root| {
        ctx.pascal.scopes.push(PascalScope::default());
        ctx.learn_pascal_variable(find(root, "assignment", 0));
        ctx.learn_pascal_variable(find(root, "exprCall", 0));
        ctx.pascal.assigned.len()
    });
    assert_eq!(assigned, 0);
}
