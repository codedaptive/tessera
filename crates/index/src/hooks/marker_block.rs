//! `marker_block`: the shell block written into each hook.

use super::hook_markers::{MARKER_BEGIN, MARKER_END, ROOT_PREFIX};
use ::shared::{PROGRAM_NAME, UNATTENDED_PROGRAM_NAME};

/// The fork's `markerBlock`, word for word except for the program it names: the commands git runs later name
/// `UNATTENDED_PROGRAM_NAME` and the uninit hint a person reads names `PROGRAM_NAME`. Runs `<program> sync <root>` in
/// the background so it never blocks git, guarded by `command -v` so it does nothing when the CLI is not on `PATH`. Git
/// runs hooks from the top of the work tree, so the block names its root: a sub-project's index would otherwise never
/// be found. The begin and end markers keep the fork's text, so a block the fork installed is still found and replaced.
pub(super) fn marker_block(root: &str) -> String {
    marker_block_with(root, UNATTENDED_PROGRAM_NAME)
}

/// `marker_block` with the run-later command name passed in, so a test can tell it apart from `PROGRAM_NAME`.
pub(super) fn marker_block_with(root: &str, run_later: &str) -> String {
    [
        MARKER_BEGIN.to_string(),
        "# Keeps the CodeGraph index fresh while the live file watcher is off".into(),
        "# (e.g. WSL2 /mnt drives). Runs in the background so it never blocks git.".into(),
        format!("# Managed by codegraph; remove with `{PROGRAM_NAME} uninit` or delete this block."),
        format!("{ROOT_PREFIX}{root}"),
        format!("if command -v {run_later} >/dev/null 2>&1; then"),
        format!("  ( {run_later} sync {} >/dev/null 2>&1 & ) >/dev/null 2>&1", shell_quote(root)),
        "fi".into(),
        MARKER_END.to_string(),
    ]
    .join("\n")
}

/// Single-quoted for `sh`: each `'` becomes `'\''`.
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
