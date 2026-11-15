//! `write_grep_answer`: a grep answer to the streams and the exit code (fork grep-command.ts `runGrepCommand`,
//! the result and its catch).

use ::tool_grep::grep::format::{format_grep_result, grep_result_json, zero_hit_note};
use ::tool_grep::grep::result::GrepResult;
use ::tool_support::text_search::GrepError;
use std::io::Write;

/// `--json`: the result as JSON on `out`, zero hits included. Zero hits: the note on `err`, `out` empty. Hits: the
/// formatted result on `out`. Each is exit 0. An error is one `✗` line on `err` and exit 1. A failed write is not
/// reported: the exit code says how the search went.
pub(crate) fn write_grep_answer(
    answer: Result<GrepResult, GrepError>,
    pattern: &str,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match answer {
        Ok(result) if json => {
            let _ = writeln!(out, "{}", grep_result_json(&result));
            0
        }
        Ok(result) if result.total_hits == 0 => {
            let _ = writeln!(err, "{}", zero_hit_note(&result));
            0
        }
        Ok(result) => {
            let _ = out.write_all(format_grep_result(&result).as_bytes());
            0
        }
        Err(error) => {
            let _ = writeln!(err, "✗ {}", error_text(error, pattern));
            1
        }
    }
}

/// The message after `✗`: a bad pattern names it, a failed search says so, the others print as they are.
fn error_text(error: GrepError, pattern: &str) -> String {
    match error {
        GrepError::Pattern(message) => format!("invalid pattern \"{pattern}\": {message}"),
        GrepError::Scope(message) | GrepError::RgMissing(message) => message,
        GrepError::Failed(message) => format!("grep failed: {message}"),
    }
}
