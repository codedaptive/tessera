use super::{
    candidate_values,
    test_support::{find, with_tree},
    CaptureMode,
};
#[test]
fn parameter_storage_and_destructuring_do_not_capture_aliases() {
    with_tree("typescript", "obj.cb = cb; const { x } = cb;", |root| {
        assert!(candidate_values(
            find(root, "assignment_expression"),
            CaptureMode::Rhs,
            Some("right"),
            "obj.cb = cb; const { x } = cb;"
        )
        .is_empty());
        assert!(candidate_values(
            find(root, "variable_declarator"),
            CaptureMode::Varinit,
            Some("value"),
            "obj.cb = cb; const { x } = cb;"
        )
        .is_empty());
    });
}
