use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::flow_edge_marks;
use ::shared::EdgeKind;
use serde_json::json;

#[test]
fn flow_edge_marks_prints_the_marks_the_edge_carries() {
    let source = sym("alpha", 1, 2);
    let near = sym("beta", 3, 4);
    let mut far = near.clone();
    far.file_path = "b.ts".into();
    let exact = || Some(json!({"resolvedBy":"exact-match","confidence":0.9}));
    let rows = [
        ("unmarked", EdgeKind::Calls, None, &far, ""),
        ("cross-file exact match", EdgeKind::Calls, exact(), &far, " [name only]"),
        ("same-file exact match", EdgeKind::Calls, exact(), &near, ""),
        (
            "fuzzy at 0.5",
            EdgeKind::Calls,
            Some(json!({"resolvedBy":"fuzzy","confidence":0.5})),
            &far,
            " [name only] [low confidence 0.5]",
        ),
        (
            "reference at 0.75",
            EdgeKind::References,
            Some(json!({"confidence":0.75})),
            &far,
            " [low confidence 0.75]",
        ),
    ];
    for (case, kind, metadata, target, expected) in rows {
        let mut e = edge("alpha", "beta", kind);
        e.metadata = metadata.map(|m| serde_json::from_value(m).unwrap());
        assert_eq!(flow_edge_marks(&e, &source, target), expected, "{case}");
    }
}
