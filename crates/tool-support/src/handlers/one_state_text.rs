//! `one_state_text`: a tool's text answer from its one-state read, ending with the state it was read from.

use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use crate::completeness::{completeness_line, index_state_line, stale_file_lines, unsettled_completeness};
use crate::text::truncate_output_leaving;

/// The text answer of a one-state read (SPEC-codegraph-server rules 45, 53 and 54). A `Failed` answer is returned as
/// it is. An `Answer` ends with its `tail`, then, after a blank line, one line each: its completeness line (with
/// `add_state`'s `incomplete-index` and `stale` reasons, `stale` naming the used files that differ on disk), when it
/// has a completeness; a `Stale:` line for each of those files (`stale_file_lines`), with or without a completeness;
/// and last the `Index:` lines of the states it was read from. The body before them is cut shorter to leave that end
/// room (`truncate_output_leaving`). An `Unsettled` read has no rows: `unsettled_completeness`'s line, then the
/// `Index:` lines of the last states seen.
pub fn one_state_text(outcome: StateRead<OneStateAnswer>, stale: &[String]) -> ToolResult {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let judged = completeness.map(|mut judged| {
                judged.add_state(&states, stale);
                format!("{}\n", completeness_line(&judged))
            });
            let listed = if stale.is_empty() { String::new() } else { format!("{}\n", stale_file_lines(stale)) };
            let end = format!("{tail}\n\n{}{listed}{}", judged.unwrap_or_default(), index_state_line(&states));
            ToolResult::text(format!("{}{end}", truncate_output_leaving(&body, end.encode_utf16().count())))
        }
        StateRead::Unsettled { states } => ToolResult::text(format!(
            "{}\n{}",
            completeness_line(&unsettled_completeness()),
            index_state_line(&states)
        )),
    }
}
