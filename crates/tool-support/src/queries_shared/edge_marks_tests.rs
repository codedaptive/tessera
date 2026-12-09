use super::mark_edge::mark_edge;
use ::shared::EdgeKind;
use serde_json::{json, Value};

/// The `confidence` field's doc: booleans and numeric strings read as numbers, an unreadable value NaN, and a NaN
/// confidence is not low. (No confidence recorded is a row of `mark_edge_tests`.)
#[test]
fn marks_carry_the_confidence_as_read() {
    // (recorded confidence, low confidence, confidence)
    let cases: Vec<(Value, bool, f64)> = vec![
        (json!("0.5"), true, 0.5),
        (json!("0.9"), false, 0.9),
        (json!(true), false, 1.0),
        (json!(false), true, 0.0),
        (json!("high"), false, f64::NAN),
        (json!({"score": 0.5}), false, f64::NAN),
    ];
    for (recorded, low_confidence, confidence) in cases {
        let metadata = json!({"resolvedBy": "import", "confidence": recorded});
        let marks = mark_edge(EdgeKind::Calls, metadata.as_object(), Some("a.ts"), Some("b.ts"));
        assert_eq!(marks.low_confidence, low_confidence, "{recorded}");
        assert!(
            marks.confidence == confidence || (marks.confidence.is_nan() && confidence.is_nan()),
            "{recorded}: got {}, expected {confidence}",
            marks.confidence
        );
    }
}
