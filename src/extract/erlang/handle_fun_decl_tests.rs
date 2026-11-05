use super::test_support::*;

#[test]
fn continuation_extends_end_line_but_keeps_the_first_end_column() {
    let result = run("-module(m).\nf(X) -> ok;\nf(X) -> longer_atom.\n");
    let function = named(&result, "f");
    assert_eq!(
        (function.start_line, function.end_line, function.end_column),
        (2, 3, 11)
    );
    assert_eq!(result.nodes.iter().filter(|n| n.name == "f").count(), 1);
}
