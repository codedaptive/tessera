//! `write_partial_index_sign`: the partial-index sign after a tool form's answer from a partial folder.

use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;

/// Writes `PARTIAL_INDEX_SIGN` after `answer`, exactly what the command wrote to `out` as its answer. A JSON answer
/// gets the sign on `err` as one line, so stdout stays one parseable document (the MCP form makes the sign its own
/// content item for the same reason). Any other answer gets it on `out`, a blank line after the answer's text (none
/// when the answer is empty), ending in a newline. A failed write is not reported, as the writers' own are not.
pub(crate) fn write_partial_index_sign(answer: &str, out: &mut dyn Write, err: &mut dyn Write) {
    if serde_json::from_str::<serde_json::Value>(answer).is_ok() {
        let _ = writeln!(err, "{PARTIAL_INDEX_SIGN}");
        return;
    }
    let separator = match answer {
        "" => "",
        text if text.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    let _ = writeln!(out, "{separator}{PARTIAL_INDEX_SIGN}");
}
