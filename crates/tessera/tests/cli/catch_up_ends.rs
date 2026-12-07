//! How many catch-up jobs on one root the builder has recorded as ended, read from its job log.
//! No sibling test: test support for the CLI ZITs, which prove it by waiting through it (`wait_for_catch_up`).

use std::path::Path;

use ::shared::git::canonical_path;

/// How many lines of `<state>/builder.log` end with ` job end catch-up <root key> ok`
/// (`crates/builder/src/builder/format_job_line.rs`). The root key is `root`'s canonical path, as the builder spells
/// the roots it holds (`crates/builder/src/builder/root_key.rs`): on macOS a temporary folder's key starts
/// `/private/var/`. A missing log counts 0.
pub(crate) fn catch_up_ends(state: &Path, root: &Path) -> usize {
    let end = format!(" job end catch-up {} ok", canonical_path(root).to_string_lossy());
    std::fs::read_to_string(state.join("builder.log"))
        .unwrap_or_default()
        .lines()
        .filter(|line| line.ends_with(&end))
        .count()
}
