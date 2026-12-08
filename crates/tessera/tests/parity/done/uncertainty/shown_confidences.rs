//! The confidence values the answers show, for rule 51's table check.
use serde_json::Value;

use super::{explore_edge_lines, AnswerKind};
use crate::answer_json::answer_json;
use crate::scorecard::strip_marks;

/// Each distinct confidence value the answers show, ascending: the `n` of explore's `[low confidence <n>]` marks,
/// the `confidence` of impact JSON edges (marked edges carry it beside their `metadata`), and each suspects JSON
/// edge's `confidence`. Other kinds show none.
pub fn shown_confidences<'a>(answers: impl IntoIterator<Item = (AnswerKind, &'a str)>) -> Vec<f64> {
    let mut shown: Vec<f64> = Vec::new();
    for (kind, text) in answers {
        match kind {
            AnswerKind::ExploreText => {
                shown.extend(explore_edge_lines(text).iter().filter_map(|edge| strip_marks(&edge.text).1));
            }
            AnswerKind::ImpactJson => shown.extend(json_confidences(text, "definitions")),
            AnswerKind::Suspects => shown.extend(json_confidences(text, "suspects")),
            _ => {}
        }
    }
    shown.sort_by(f64::total_cmp);
    shown.dedup();
    shown
}

/// The `confidence` of each `edges` item of each item of the JSON answer's `list` array.
fn json_confidences(text: &str, list: &str) -> Vec<f64> {
    let json = answer_json(text);
    let items = json.as_ref().and_then(|j| j.get(list)).and_then(Value::as_array).into_iter().flatten();
    items
        .flat_map(|item| item.get("edges").and_then(Value::as_array).into_iter().flatten())
        .filter_map(|edge| edge.get("confidence").and_then(Value::as_f64))
        .collect()
}
