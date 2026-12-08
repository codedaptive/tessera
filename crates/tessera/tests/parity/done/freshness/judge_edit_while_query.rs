//! The judge of Done 15's edit-while-query case (SPEC-codegraph-server rules 54 and 55).
use super::{case_verdict, is_source_line, split_raw, step_state, CaseFiles};
use crate::done::RuleVerdict;

/// The case's steps, in the order they ran: two queries started before the edit landed, then the same two after.
const STEPS: [&str; 4] = ["during-explore", "during-node", "after-explore", "after-node"];

/// One rule 55 verdict per step of the case (cases/edit-while-query.sh): the answer names a state, and either
/// says its read was unsettled, or shows the new function `fn` (facts) consistently: its source with the `marker`
/// and its edge to `callee` (`<fn> → <callee>` in explore's relationships, node's `**Calls →**` trail naming
/// `<callee> (`), or neither (an older state, or the file's source left out). FAIL: the marker without the edge or
/// the edge without the marker (lines from disk beside relationships from an older state), or the marker shown while
/// the file is listed `Stale:`.
pub fn judge_edit_while_query(case: &CaseFiles) -> Vec<RuleVerdict> {
    let facts = ["file", "fn", "callee", "marker"].map(|key| case.facts.get(key).map(String::as_str));
    let [Some(file), Some(fn_name), Some(callee), Some(marker)] = facts else {
        let why = "facts.tsv lacks file, fn, callee or marker: the case did not run".to_string();
        return vec![case_verdict(55, &case.case, "facts", Err((None, why)), OWNER_EXPLORE)];
    };
    let edge_words = format!("{fn_name} → {callee}");
    let trail_words = format!("{callee} (");
    STEPS
        .iter()
        .map(|step| {
            let owner = if step.ends_with("node") { OWNER_NODE } else { OWNER_EXPLORE };
            let outcome = step_state(case, step).map_err(|why| (None, why)).and_then(|(text, state)| {
                if state.unsettled {
                    return Ok(Some(state.line));
                }
                let lines = split_raw(text).stdout;
                let find = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|line| pred(line)).map(|at| at + 1);
                let shown = find(&|line| is_source_line(line) && line.contains(marker));
                let edge = find(&|line| {
                    !is_source_line(line)
                        && (line.contains(&edge_words) || (line.starts_with("**Calls →**") && line.contains(&trail_words)))
                });
                let stale = state.stale.iter().any(|path| path == file);
                match (shown, edge) {
                    (Some(at), _) if stale => Err((Some(at), format!("shows `{marker}` from disk while it lists {file} stale"))),
                    (Some(_), Some(_)) | (None, None) => Ok(Some(state.line)),
                    (Some(at), None) => Err((Some(at), format!("shows `{marker}` but no edge {edge_words}: lines from disk beside relationships from an older state"))),
                    (None, Some(at)) => Err((Some(at), format!("shows the edge {edge_words} but not `{marker}`: relationships from a newer state than the source"))),
                }
            });
            case_verdict(55, &case.case, step, outcome, owner)
        })
        .collect()
}

/// Explore's read: caught up once, and read again, only when the read used a file that differs on disk.
const OWNER_EXPLORE: &str = "tools crates/tool-explore/src/handlers/explore/explore_parts.rs:48";
/// Node's section: a file that differs on disk gets the stale section, its source left out.
const OWNER_NODE: &str = "tools crates/tool-node/src/handlers/node/render_node_section.rs:20";
