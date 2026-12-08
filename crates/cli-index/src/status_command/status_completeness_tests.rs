use super::render_status_text_tests::layer;
use super::status_completeness::status_completeness;
use store::IndexCompletion;
use tool_support::completeness::completeness_line;

#[test]
fn some_only_when_a_layer_is_not_complete() {
    let unfinished = Some("May be missing edges: the index's last build or sync did not finish".to_string());
    for (name, completions, expected) in [
        ("all complete", vec![IndexCompletion::Complete, IndexCompletion::Complete], None),
        ("incomplete", vec![IndexCompletion::Complete, IndexCompletion::Incomplete], unfinished.clone()),
        ("unrecorded", vec![IndexCompletion::Unrecorded], unfinished.clone()),
    ] {
        let states: Vec<_> = completions
            .into_iter()
            .map(|completion| store::LayerState { completion, ..layer("/repo/.codegraph/codegraph.db", Some("abc"), 4) })
            .collect();
        assert_eq!(status_completeness(&states).as_ref().map(completeness_line), expected, "{name}");
    }
}
