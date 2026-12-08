//! Rule 46 on one answer: each reason it may be missing edges is one of the closed list, in its words.
use super::{completeness_line_details, completeness_stream, reason_kind_of, stdout_json, DoneAnswer};
use crate::done::RuleVerdict;

/// Where the words of each reason are written.
const WORDS_OWNER: &str = "tools crates/tool-support/src/completeness/reason_details.rs:15";
/// Where a JSON reason's `kind` is written.
const KIND_OWNER: &str = "tools crates/tool-support/src/completeness/reason_kind.rs:27";

/// One reason as the answer gives it: its JSON `kind` (None in text, which prints only the words) and its words.
type Reason = (Option<String>, String);

/// Rule 46's verdict on `answer`, or None when it gives no completeness to judge (rule 45's verdict says so) and was
/// not cut short. Each reason must be the words `reason_kind_of` knows, with what they apply to, and in JSON its
/// `kind` must be the kind of those words, so every kind is in the closed list. An answer cut short (an id naming
/// `cut-short`, or a JSON object with `"truncated": true`) must give the `cut-short` reason.
pub fn judge_reasons(answer: &DoneAnswer) -> Option<RuleVerdict> {
    let json = stdout_json(answer);
    let truncated = json.as_ref().is_some_and(|value| value["truncated"] == true);
    let cut = answer.id.contains("cut-short") || truncated;
    let (reasons, line) = match &json {
        Some(value) => (json_reasons(&value["completeness"]), None),
        None => text_reasons(answer),
    };
    if reasons.is_none() && !cut {
        return None;
    }
    let reasons = reasons.unwrap_or_default();
    let bad = reasons.iter().find(|(kind, words)| match kind {
        Some(kind) => reason_kind_of(words) != Some(kind.as_str()),
        None => reason_kind_of(words).is_none(),
    });
    let given_cut = reasons.iter().any(|(_, words)| reason_kind_of(words) == Some("cut-short"));
    let (failure, owner) = match bad {
        Some((Some(kind), words)) => (Some(format!("reason {kind}: `{words}` is not its kind's words")), KIND_OWNER),
        Some((None, words)) => (Some(format!("`{words}` is no rule 46 reason with what it applies to")), WORDS_OWNER),
        None if cut && !given_cut => (Some("cut short, but no cut-short reason".into()), cut_owner(answer)),
        None => (None, WORDS_OWNER),
    };
    Some(RuleVerdict { rule: 46, answer: answer.id.clone(), line, failure, owner: owner.to_string() })
}

/// The reasons of a JSON completeness object; None when it has no `reasons` list.
fn json_reasons(completeness: &serde_json::Value) -> Option<Vec<Reason>> {
    let reasons = completeness["reasons"].as_array()?;
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
    Some(reasons.iter().map(|r| (r["kind"].as_str().map(str::to_string), text(&r["detail"]))).collect())
}

/// The reasons of the answer's first text completeness line, with its raw line number; None when it has none.
fn text_reasons(answer: &DoneAnswer) -> (Option<Vec<Reason>>, Option<usize>) {
    let (lines, offset) = completeness_stream(answer);
    lines
        .iter()
        .enumerate()
        .find_map(|(index, line)| {
            let details = completeness_line_details(line)?;
            let reasons = details.into_iter().map(|words| (None, words.to_string())).collect();
            Some((Some(reasons), Some(offset + index + 1)))
        })
        .unwrap_or((None, None))
}

/// Where the answer decides whether its limit or depth cut it short.
fn cut_owner(answer: &DoneAnswer) -> &'static str {
    match (answer.tool.as_str(), answer.cli) {
        ("callers", true) => "server crates/cli-nav/src/nav_commands/graph/callers_answer.rs:97",
        ("callers", false) => "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:80",
        ("impact", _) => "tools crates/tool-nav/src/handlers/impact/impact_completeness.rs:24",
        _ => "tools crates/tool-support/src/completeness/reason_details.rs:26",
    }
}
