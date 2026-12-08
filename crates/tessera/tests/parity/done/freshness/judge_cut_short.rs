//! The judge of Done 15's cut-short case (SPEC-codegraph-server rule 56).
use super::{case_verdict, step_state, CaseFiles};
use crate::done::RuleVerdict;

/// Where an answer's state adds `incomplete-index`: a layer whose last job did not finish, or has no record of one.
const OWNER: &str = "tools crates/tool-support/src/completeness/completeness_add_state.rs:14";

/// One rule 56 verdict per callers answer (`callers-text`, `callers-json`) asked after the case's cold build was killed
/// partway (cases/cut-short.sh). PASS: the answer names a state and gives `incomplete-index`, or its write count is at
/// least 1, so a job finished after the kill and the index is at a finished state. FAIL: a finished-looking answer
/// from the half-built index (write 0 and no `incomplete-index`), or no state named. When facts.tsv does not say
/// `killed yes`, the case could not be scripted, which is one FAIL naming its `why`.
pub fn judge_cut_short(case: &CaseFiles) -> Vec<RuleVerdict> {
    if case.facts.get("killed").map(String::as_str) != Some("yes") {
        let why = case.facts.get("why").map_or("the case did not run", String::as_str);
        let failure = format!("the build could not be cut short: {why}");
        return vec![case_verdict(56, &case.case, "index", Err((None, failure)), OWNER)];
    }
    ["callers-text", "callers-json"]
        .iter()
        .map(|step| {
            let outcome = step_state(case, step).map_err(|why| (None, why)).and_then(|(_, state)| {
                if state.incomplete || state.layers[0].writes > 0 {
                    Ok(Some(state.line))
                } else {
                    let failure = "a half-built index answered as finished: write 0 with no `incomplete-index`";
                    Err((Some(state.line), failure.to_string()))
                }
            });
            case_verdict(56, &case.case, step, outcome, OWNER)
        })
        .collect()
}
