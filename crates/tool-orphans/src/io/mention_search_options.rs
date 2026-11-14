//! `mention_search_options`: the text-mention search's grep options (fork index.ts `mentionSearchBatchBytes`).

use tool_support::text_search::GrepOptions;

/// Grep's defaults with `max_hits`. On Windows the path batch is 8 KiB: grep's 200 KB default would overrun the
/// 32,767-unit command line beside the 16 KiB mention pattern. Elsewhere grep keeps its own batch size.
pub fn mention_search_options(max_hits: usize) -> GrepOptions {
    let defaults = GrepOptions::default();
    GrepOptions {
        max_hits,
        batch_bytes: if cfg!(windows) { 8 * 1024 } else { defaults.batch_bytes },
        ..defaults
    }
}
