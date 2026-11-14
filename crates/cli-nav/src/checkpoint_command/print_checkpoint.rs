//! `print_checkpoint`: the `checkpoint` command's output and exit status (fork 4fdda779 cli.ts:340-345,
//! runCheckpointCommand; cli.ts:225-228 writeNotFreshNote).

use super::{checkpoint_args::CheckpointArgs, format_checkpoint_json::format_checkpoint_json};
use ::tool_support::checkpoint::{format_checkpoint_text, AnswerCheckpoint};
use std::io::Write;

/// The fork's `EXIT_NOT_FRESH`: files still pending, or the count unknown.
const EXIT_NOT_FRESH: i32 = 3;

/// The text checkpoint (with its `Note:` line when it has one) on `out`, or with `-j` one JSON line on `out` and,
/// for a `--fresh` that ended not fresh, the `Note:` line alone on `err`. 0 when fresh, else 3; a write error is
/// its text.
pub(crate) fn print_checkpoint(
    cp: &AnswerCheckpoint,
    args: &CheckpointArgs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let text = format_checkpoint_text(cp);
    let written = if args.json {
        writeln!(out, "{}", format_checkpoint_json(cp)).and_then(|()| match text.lines().nth(1) {
            Some(note) if args.fresh && !cp.fresh => writeln!(err, "{note}"),
            _ => Ok(()),
        })
    } else {
        writeln!(out, "{text}")
    };
    written.map_err(|error| error.to_string())?;
    Ok(if cp.fresh { 0 } else { EXIT_NOT_FRESH })
}
