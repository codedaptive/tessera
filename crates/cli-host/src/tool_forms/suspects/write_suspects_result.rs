//! `write_suspects_result`: `handle_suspects`'s answer to the streams and the exit code (fork
//! resolution/extension.ts `registerSuspectsCommand`'s writes).

use ::server_core::protocol::ToolResult;
use std::io::Write;

/// Each line gets a newline added, since the handler's text ends without one. A tool error (a failed store read)
/// goes to `err` after `✗ suspects failed: `, exit 1; text starting with `✗` (a refused argument) goes to `err`,
/// exit 1; the report goes to `out`, exit 0. A failed write is not reported: the exit code says how the command
/// went.
pub(crate) fn write_suspects_result(result: &ToolResult, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let text: String = result.content.iter().map(|content| content.text.as_str()).collect();
    if result.is_error {
        let _ = writeln!(err, "✗ suspects failed: {text}");
        return 1;
    }
    if text.starts_with('✗') {
        let _ = writeln!(err, "{text}");
        return 1;
    }
    let _ = writeln!(out, "{text}");
    0
}
