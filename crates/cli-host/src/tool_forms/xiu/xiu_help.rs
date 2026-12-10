//! `xiu_help`: a Xiu command's help in Commander's 80-column layout, written out.

use ::cli_support::{command_help_row, commander_help_item, wrap_words, HELP_WIDTH};
use ::shared::PROGRAM_NAME;
use std::io::Write;

/// The options every Xiu command takes, as (term, description).
const OPTIONS: [(&str, &str); 3] = [
    (
        "-p, --path <path>",
        "Project path (default: the nearest indexed project at or above the current directory)",
    ),
    ("--json", "Output as JSON"),
    ("-h, --help", "display help for command"),
];

/// Writes the help for `command` on `out` and returns 0: the usage line with its program-help term, its
/// program-help description wrapped at 80 columns, then the options as Commander's rows with terms padded to the
/// longest. A command with no program-help row gets the usage line `<command> [options]` and the options, with no
/// description. A failed write is `✗ <command> failed: <error>` on `err`, exit 1.
pub(crate) fn xiu_help(command: &str, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let term_width = OPTIONS.iter().map(|(term, _)| term.chars().count()).max().unwrap_or(0);
    let options: String =
        OPTIONS.iter().map(|(term, description)| commander_help_item(term, term_width, description)).collect();
    let help = match command_help_row(command) {
        Some((term, description)) => format!(
            "Usage: {PROGRAM_NAME} {term}\n\n{}\n\nOptions:\n{options}",
            wrap_words(&description, HELP_WIDTH).join("\n")
        ),
        None => format!("Usage: {PROGRAM_NAME} {command} [options]\n\nOptions:\n{options}"),
    };
    match write!(out, "{help}") {
        Ok(()) => 0,
        Err(error) => {
            let _ = writeln!(err, "✗ {command} failed: {error}");
            1
        }
    }
}
