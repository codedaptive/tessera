//! The text a Done 13, 14 or 15 run prints: one line per verdict, each naming where the judged shape is printed,
//! then a tally.
use std::collections::BTreeSet;

use super::RuleVerdict;

/// One line per verdict in the given order, then `done-<item>: judged <a> answers, <p> PASS, <f> FAIL`, where `a`
/// counts distinct answer ids and `p` and `f` count verdicts.
pub fn render_verdicts(item: u8, verdicts: &[RuleVerdict]) -> String {
    let mut text = String::new();
    for verdict in verdicts {
        let (rule, answer, owner) = (verdict.rule, &verdict.answer, &verdict.owner);
        let entry = match (&verdict.failure, verdict.line) {
            (None, _) => format!("rule {rule} {answer}: PASS ({owner})\n"),
            (Some(failure), Some(line)) => {
                format!("rule {rule} {answer}: FAIL: {failure} (line {line}; {owner})\n")
            }
            (Some(failure), None) => format!("rule {rule} {answer}: FAIL: {failure} ({owner})\n"),
        };
        text.push_str(&entry);
    }
    let answers: BTreeSet<&str> = verdicts
        .iter()
        .map(|verdict| verdict.answer.as_str())
        .collect();
    let failed = verdicts
        .iter()
        .filter(|verdict| verdict.failure.is_some())
        .count();
    text.push_str(&format!(
        "done-{item}: judged {} answers, {} PASS, {failed} FAIL\n",
        answers.len(),
        verdicts.len() - failed
    ));
    text
}
