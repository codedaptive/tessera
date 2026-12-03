//! `render_orphans_answer`: an orphans answer read from one state of the index, as the text the tool returns.

use crate::orphans::OrphansAnswer;
use crate::render::{json_report, text_report};
use ::store::StateRead;
use ::tool_support::completeness::{
    completeness_json, completeness_line, index_state_json, index_state_line, stale_file_lines,
    unsettled_completeness,
};

/// The orphans answer of a one-state read (SPEC-codegraph-server rules 45, 53 and 54). `Guidance` (a refusal before
/// the index was read) is returned as it is, with no `Index:` lines. `ReadGuidance` has no JSON form, so in either
/// format it is its text, a blank line, the `Stale:` lines of `stale` when there are any, then the `Index:` lines of
/// the states it was read from, with no closing newline. A report gets `add_state`'s `incomplete-index` and `stale`
/// reasons (`stale` naming the listed files that differ on disk), `stale` as its `stale_files` and the states it was
/// read from, then is rendered in its own format: text, or JSON with a closing newline. An `Unsettled` read has no
/// report: `unsettled_completeness` and the last states seen, as text (its completeness line, the `Index:` lines, a
/// closing newline) or, when `json`, as a JSON object of `completeness` and `indexState` with a closing newline.
pub(crate) fn render_orphans_answer(outcome: StateRead<OrphansAnswer>, stale: &[String], json: bool) -> String {
    match outcome {
        StateRead::Read { value: OrphansAnswer::Guidance(text), .. } => text,
        StateRead::Read { value: OrphansAnswer::ReadGuidance { text, .. }, states } => {
            let stale_lines = if stale.is_empty() { String::new() } else { format!("{}\n", stale_file_lines(stale)) };
            format!("{text}\n\n{stale_lines}{}", index_state_line(&states))
        }
        StateRead::Read { value: OrphansAnswer::Report { mut output, json: as_json }, states } => {
            output.completeness.add_state(&states, stale);
            output.index_state = states;
            output.stale_files = stale.to_vec();
            if as_json {
                format!("{}\n", json_report(&output))
            } else {
                text_report(&output)
            }
        }
        StateRead::Unsettled { states } if json => {
            let value = serde_json::json!({
                "completeness": completeness_json(&unsettled_completeness()),
                "indexState": index_state_json(&states),
            });
            // Serializing a `Value` cannot fail: every key is a string.
            format!("{}\n", serde_json::to_string_pretty(&value).unwrap_or_default())
        }
        StateRead::Unsettled { states } => {
            format!("{}\n{}\n", completeness_line(&unsettled_completeness()), index_state_line(&states))
        }
    }
}
