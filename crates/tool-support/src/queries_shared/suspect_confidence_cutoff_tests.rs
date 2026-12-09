use super::mark_edge::mark_edge;
use ::shared::EdgeKind;
use serde_json::json;

/// Rule 50: low-confidence is strictly below 0.8. With `mark_edge_tests`' row at exactly 0.8 (not low), the two
/// doubles next to 0.8 pin the cutoff to exactly 0.8, which its 0.79999 row does not.
#[test]
fn the_cutoff_is_exactly_0_8_and_strict() {
    let just_below = f64::from_bits(0.8f64.to_bits() - 1);
    let just_above = f64::from_bits(0.8f64.to_bits() + 1);
    // (confidence, low confidence)
    let cases = [(just_below, true), (just_above, false)];
    for (confidence, low_confidence) in cases {
        let metadata = json!({"resolvedBy": "import", "confidence": confidence});
        let marks = mark_edge(EdgeKind::Calls, metadata.as_object(), Some("a.ts"), Some("b.ts"));
        assert_eq!(marks.low_confidence, low_confidence, "{confidence:?}");
    }
}
