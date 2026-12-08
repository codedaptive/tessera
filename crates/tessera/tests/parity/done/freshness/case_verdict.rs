//! A freshness case's verdict on one step.
use crate::done::RuleVerdict;

/// The verdict of `rule` on step `step` of `case`, answer id `case/<case>/<step>`: PASS when `outcome` is Ok, else
/// FAIL with its words; the line is the outcome's when it has one.
pub fn case_verdict(
    rule: u8,
    case: &str,
    step: &str,
    outcome: Result<Option<usize>, (Option<usize>, String)>,
    owner: &str,
) -> RuleVerdict {
    let (line, failure) = match outcome {
        Ok(line) => (line, None),
        Err((line, why)) => (line, Some(why)),
    };
    RuleVerdict { rule, answer: format!("case/{case}/{step}"), line, failure, owner: owner.to_string() }
}
