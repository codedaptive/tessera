//! `one_state_text`: a tool's text answer from its one-state read, ending with the state it was read from.

use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use crate::completeness::{
    completeness_line, index_state_line, reason_details, stale_block, unsettled_text, ReasonKind,
};
use crate::text::truncate_output;

/// What cut the body short, as the `cut-short` reason names it: `truncate_output`'s cap.
const OUTPUT_CAP: &str = "the 15,000-unit output cap";

/// The text answer of a one-state read (SPEC-codegraph-server rules 45, 53 and 54). A `Failed` answer is returned as
/// it is. An `Answer` ends with its `tail`, then, after a blank line, one line each: its completeness line (with
/// `add_state`'s `incomplete-index` and `stale` reasons, `stale` naming the used files that differ on disk), when it
/// has a completeness; a `Stale:` line for each of those files (`stale_block`), with or without a completeness; and
/// last the `Index:` lines of the states it was read from. The body is cut at the fork's cap (`truncate_output`) and
/// the end follows the cut, changing no entry of the fork's answer; when the cap cut the body, the completeness (if
/// any) also gets the `cut-short` reason "cut short by the 15,000-unit output cap" (rule 46), added after
/// `add_state`'s and printed where `completeness_line` sorts it (rule 46's order). An `Unsettled` read has no rows:
/// `unsettled_text` of the last states seen.
pub fn one_state_text(outcome: StateRead<OneStateAnswer>, stale: &[String]) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let kept = truncate_output(&body);
            let cut = kept != body;
            let judged = completeness.map(|mut judged| {
                judged.add_state(&states, stale);
                if cut {
                    judged.add(reason_details(ReasonKind::CutShort, 0, &[OUTPUT_CAP]));
                }
                format!("{}\n", completeness_line(&judged))
            });
            let end =
                format!("{tail}\n\n{}{}{}", judged.unwrap_or_default(), stale_block(stale), index_state_line(&states));
            ToolResult::text(format!("{kept}{end}"))
        }
        StateRead::Unsettled { states } => ToolResult::text(unsettled_text(&states)),
    }
}
