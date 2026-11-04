//! Indexed paths that should not outrank first-party code.

use std::path::Path;

use super::load_parsed_config::load_parsed_config;

/// Owned, trimmed `deprioritize` patterns, mtime-cached. Missing or invalid config returns no patterns.
/// These settings are for ranking consumers; this loader neither ranks nor excludes files.
pub fn load_deprioritize_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).deprioritize
}
