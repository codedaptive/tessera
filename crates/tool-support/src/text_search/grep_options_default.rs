use super::{GrepOptions, DEFAULT_MAX_HITS};

impl Default for GrepOptions {
    /// Port of grep-core.ts `GrepOptions`'s defaults, including its MAX_ARGV_BYTES budget.
    fn default() -> Self {
        Self {
            in_prefix: None,
            fixed: false,
            ignore_case: false,
            max_hits: DEFAULT_MAX_HITS,
            rg_path: None,
            // The fork's MAX_ARGV_BYTES leaves room for flags and the environment.
            batch_bytes: 200 * 1024,
            strict: false,
            focus: None,
        }
    }
}
