//! The judge of Done 15's branch-switch case (SPEC-codegraph-server rule 55, its branch-switch bullet).
use super::{case_verdict, is_source_line, same_revision, split_raw, step_state, CaseFiles};
use crate::done::RuleVerdict;

/// Explore's read: caught up once, and read again, only when the read used a file that differs on disk.
const OWNER_EXPLORE: &str = "tools crates/tool-explore/src/handlers/explore/explore_parts.rs:48";
/// Node's section: a file that differs on disk gets the stale section, its source left out.
const OWNER_NODE: &str = "tools crates/tool-node/src/handlers/node/render_node_section.rs:20";

/// Three rule 55 verdicts on the case (cases/branch-switch.sh), after a checkout from `pin` to `old` (facts). Each of
/// the two answers asked at once (`at-once-explore` on the differing `file`, `at-once-node` on `symbol`, the function
/// only the pin's copy defines) passes when its read was unsettled, when it caught up (its top revision is `old` and no
/// source line shows `symbol`), or when it names both revisions and lists `file` as `Stale:`. The fresh answer
/// (`fresh-explore`) passes when its top revision is `old`.
pub fn judge_branch_switch(case: &CaseFiles) -> Vec<RuleVerdict> {
    let facts = ["pin", "old", "file", "symbol"].map(|key| case.facts.get(key).map(String::as_str));
    let [Some(pin), Some(old), Some(file), Some(symbol)] = facts else {
        let why = "facts.tsv lacks pin, old, file or symbol: the case did not run".to_string();
        return vec![case_verdict(55, &case.case, "facts", Err((None, why)), OWNER_EXPLORE)];
    };
    let short = |commit: &str| commit.chars().take(7).collect::<String>();
    let at_once = |step: &str| {
        let outcome = step_state(case, step).map_err(|why| (None, why)).and_then(|(text, state)| {
            let top = state.layers[0].revision.as_deref().unwrap_or("no revision");
            let lines = split_raw(text).stdout;
            if state.unsettled {
                return Ok(Some(state.line));
            }
            if same_revision(top, old) {
                return match lines.iter().position(|line| is_source_line(line) && line.contains(symbol)) {
                    None => Ok(Some(state.line)),
                    Some(at) => Err((Some(at + 1), format!("names {} but shows `{symbol}`, which only {} has", short(old), short(pin)))),
                };
            }
            let both = [pin, old].iter().all(|commit| text.contains(&short(commit)));
            let listed = state.stale.iter().any(|path| path == file);
            if same_revision(top, pin) && both && listed {
                return Ok(Some(state.line));
            }
            Err((Some(state.line), format!("names {top} after the checkout to {}, without both revisions and {file} listed stale", short(old))))
        });
        let owner = if step.ends_with("node") { OWNER_NODE } else { OWNER_EXPLORE };
        case_verdict(55, &case.case, step, outcome, owner)
    };
    let fresh = step_state(case, "fresh-explore").map_err(|why| (None, why)).and_then(|(_, state)| {
        let top = state.layers[0].revision.as_deref().unwrap_or("no revision");
        if same_revision(top, old) {
            Ok(Some(state.line))
        } else {
            Err((Some(state.line), format!("the fresh answer names {top}, not the checked-out {}", short(old))))
        }
    });
    vec![at_once("at-once-explore"), at_once("at-once-node"), case_verdict(55, &case.case, "fresh-explore", fresh, OWNER_EXPLORE)]
}
