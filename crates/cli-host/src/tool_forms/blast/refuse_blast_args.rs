//! `refuse_blast_args`: what the fork's commander refuses before `blast` runs (fork queries/blast/extension.ts
//! `registerBlastCommand`).

use super::super::commander_options::commander_options;

/// The fork's declarations; one ending in `>` takes a value.
const DECLARATIONS: [&str; 5] = [
    "-b, --base <ref>",
    "-d, --depth <n|all>",
    "-f, --format <text|json|markdown>",
    "-p, --path <path>",
    "--strict",
];

/// The whole stderr line (no newline) commander prints for `args` (the words after `blast`): a missing value, an
/// unknown option or a positional, by `commander_options`'s rules; `None` when commander would run the command.
pub(crate) fn refuse_blast_args(args: &[String]) -> Option<String> {
    commander_options(&DECLARATIONS, "blast", args).err()
}
