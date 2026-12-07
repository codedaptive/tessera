//! `render_orphans_answer`: an orphans answer read from one state of the index, as the text the tool returns.

use crate::orphans::OrphansAnswer;
use crate::render::{json_report, text_report};
use ::store::{LayerState, StateRead};
use ::tool_support::completeness::{
    completeness_json, index_state_json, index_state_line, stale_block, unsettled_json, unsettled_text, Completeness,
};

/// The orphans answer of a one-state read (SPEC-codegraph-server rules 45, 53 and 54). `Guidance` (a refusal before
/// the index was read) is returned as it is, with no `Index:` lines, in either format. `ReadGuidance` as text is its
/// text, a blank line, `stale_block(stale)`, then the `Index:` lines of the states it was read from, with no closing
/// newline; when `json`, it is `read_guidance_json`'s object. A report gets `add_state`'s `incomplete-index` and
/// `stale` reasons (`stale` naming the listed files that differ on disk), `stale` as its `stale_files` and the states
/// it was read from, then is rendered in its own format: text, or JSON with a closing newline. An `Unsettled` read has
/// no report: `unsettled_text`, or when `json` `unsettled_json`, of the last states seen, with a closing newline.
pub(crate) fn render_orphans_answer(outcome: StateRead<OrphansAnswer>, stale: &[String], json: bool) -> String {
    match outcome {
        StateRead::Read { value: OrphansAnswer::Guidance(text), .. } => text,
        StateRead::Read { value: OrphansAnswer::ReadGuidance { text, .. }, states } if json => {
            read_guidance_json(text, &states, stale)
        }
        StateRead::Read { value: OrphansAnswer::ReadGuidance { text, .. }, states } => {
            format!("{text}\n\n{}{}", stale_block(stale), index_state_line(&states))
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
        StateRead::Unsettled { states } if json => format!("{}\n", unsettled_json(&states)),
        StateRead::Unsettled { states } => format!("{}\n", unsettled_text(&states)),
    }
}

/// Guidance given after the read as a JSON object with a closing newline (SPEC-codegraph-server rules 45, 46 and 53):
/// `message` (the guidance), `completeness` (`add_state`'s reasons for `states` and `stale`), `indexState`, and
/// `staleFiles` only when `stale` is non-empty, in that order (the workspace's serde_json keeps insertion order).
fn read_guidance_json(text: String, states: &[LayerState], stale: &[String]) -> String {
    let mut completeness = Completeness::default();
    completeness.add_state(states, stale);
    let mut value = serde_json::Map::new();
    value.insert("message".into(), text.into());
    value.insert("completeness".into(), completeness_json(&completeness));
    value.insert("indexState".into(), index_state_json(states));
    if !stale.is_empty() {
        value.insert("staleFiles".into(), stale.into());
    }
    // Serializing a `Map` cannot fail: every key is a string.
    format!("{}\n", serde_json::to_string_pretty(&value).unwrap_or_default())
}
