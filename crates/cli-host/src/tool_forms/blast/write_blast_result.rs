//! `write_blast_result`: `handle_blast`'s answer to the streams and the exit code (fork blast/extension.ts
//! `registerBlastCommand`'s writes).

use ::server_core::protocol::ToolResult;
use std::io::Write;

/// A tool error, or text starting with `✗` (the handler's success-shaped refusals), goes to `err` with a newline
/// added when it has none, exit 1; anything else is the report, written to `out` as it is, exit 0. A failed write is
/// not reported: the exit code says how the command went.
pub(crate) fn write_blast_result(result: &ToolResult, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let text: String = result.content.iter().map(|content| content.text.as_str()).collect();
    if result.is_error || text.starts_with('✗') {
        let newline = if text.ends_with('\n') { "" } else { "\n" };
        let _ = write!(err, "{text}{newline}");
        return 1;
    }
    let _ = out.write_all(text.as_bytes());
    0
}
