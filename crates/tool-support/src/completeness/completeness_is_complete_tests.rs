use super::*;

#[test]
fn complete_only_with_no_reasons() {
    let one = CompletenessReason { kind: ReasonKind::Stale, detail: "1 file differs on disk from the index: a.rs".to_string() };
    let rows = [(vec![], true), (vec![one], false)];
    for (reasons, expected) in rows {
        assert_eq!(Completeness { reasons }.is_complete(), expected);
    }
}
