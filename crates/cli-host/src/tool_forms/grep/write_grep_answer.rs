//! `write_grep_answer`: a grep answer to the streams and the exit code (fork grep-command.ts `runGrepCommand`,
//! the result and its catch).

use ::cli_support::write_partial_index_sign;
use ::tool_grep::grep::format::{format_grep_result, grep_result_json, zero_hit_note};
use ::tool_grep::grep::result::GrepResult;
use ::tool_support::text_search::GrepError;
use std::io::Write;

/// `--json`: the result as JSON on `out`, zero hits included. Zero hits: the note on `err`, `out` empty. Hits: the
/// formatted result on `out`. Each is exit 0. When `partial`, each carries the partial-index sign through
/// `write_partial_index_sign`: the JSON's on `err`, the hits' on `out` after a blank line, the note's on `err` after
/// a blank line. An error is one `✗` line on `err`, exit 1, with no sign. A failed write is not reported: the exit
/// code says how the search went.
pub(crate) fn write_grep_answer(
    answer: Result<GrepResult, GrepError>,
    pattern: &str,
    json: bool,
    partial: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let text = match answer {
        Ok(result) if json => format!("{}\n", grep_result_json(&result)),
        Ok(result) if result.total_hits == 0 => {
            let note = format!("{}\n", zero_hit_note(&result));
            let _ = err.write_all(note.as_bytes());
            if partial {
                // The note's stream is `err`, so it is the writer's answer stream; text mode never writes the
                // writer's own `err`.
                let _ = write_partial_index_sign(&note, false, err, &mut std::io::sink());
            }
            return 0;
        }
        Ok(result) => format_grep_result(&result),
        Err(error) => {
            let _ = writeln!(err, "✗ {}", error_text(error, pattern));
            return 1;
        }
    };
    let _ = out.write_all(text.as_bytes());
    if partial {
        let _ = write_partial_index_sign(&text, json, out, err);
    }
    0
}

/// The message after `✗`: a bad pattern names it, a failed search says so, the others print as they are.
fn error_text(error: GrepError, pattern: &str) -> String {
    match error {
        GrepError::Pattern(message) => format!("invalid pattern \"{pattern}\": {message}"),
        GrepError::Scope(message) | GrepError::RgMissing(message) => message,
        GrepError::Failed(message) => format!("grep failed: {message}"),
    }
}
