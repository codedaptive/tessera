//! Rule 50 on an explore text answer: its marks agree with `suspects`.
use super::{explore_edge_lines, SuspectEdges};
use crate::done::RuleVerdict;
use crate::scorecard::strip_marks;

/// Where an edge's marks are decided, with suspects' own two tests (develop 0913bf9e6).
const OWNER: &str = "tools crates/tool-support/src/queries_shared/mark_edge.rs:17";
/// Rule 50's line for low confidence: the fork's cutoff for `suspects`.
const LOW_CONFIDENCE: f64 = 0.8;

/// One rule 50 verdict on the explore answer `id` (SPEC-codegraph-server rule 50), over its Relationships lines and
/// Flow arrows: each `[low confidence <n>]` has n below 0.8; `[name only]` is on `calls` edges only, the kind
/// suspects lists; and for each `<source> → <target>` name pair suspects lists that the answer shows on `calls`
/// lines, at least one of those lines carries a mark (names are not unique, so one marked line of a pair is taken
/// as the listed edge). A FAIL names the first failing line and how many failed.
pub fn judge_explore_agreement(id: &str, text: &str, suspects: &SuspectEdges) -> RuleVerdict {
    let edges = explore_edge_lines(text);
    let mut failures: Vec<(usize, String)> = Vec::new();
    for edge in &edges {
        let (_, confidence, name_only) = strip_marks(&edge.text);
        if let Some(n) = confidence.filter(|n| *n >= LOW_CONFIDENCE) {
            failures.push((edge.line, format!("`[low confidence {n}]` is not below 0.8")));
        }
        if name_only && edge.kind != "calls" {
            failures.push((edge.line, format!("`[name only]` on a {} edge; suspects lists call edges only", edge.kind)));
        }
    }
    let calls = || edges.iter().filter(|edge| edge.kind == "calls");
    for edge in calls() {
        let pair = (edge.source.clone(), edge.target.clone());
        let same = || calls().filter(move |other| other.source == edge.source && other.target == edge.target);
        let first = same().next().is_some_and(|other| other.line == edge.line);
        let marked = same().any(|other| strip_marks(&other.text).0 != other.text);
        if first && !marked && suspects.names.contains(&pair) {
            let why = format!("suspects lists {} → {}, shown with no mark", edge.source, edge.target);
            failures.push((edge.line, why));
        }
    }
    failures.sort_by_key(|(line, _)| *line);
    let first = failures.first();
    RuleVerdict {
        rule: 50,
        answer: id.to_string(),
        line: first.map(|(line, _)| *line),
        failure: first.map(|(_, why)| match failures.len() {
            1 => why.clone(),
            n => format!("{why} (and {} more)", n - 1),
        }),
        owner: OWNER.to_string(),
    }
}
