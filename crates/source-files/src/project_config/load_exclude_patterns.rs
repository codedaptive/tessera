//! Paths to exclude even when git tracks them.

use std::path::Path;

use super::load_parsed_config::load_parsed_config;

/// Owned, trimmed `exclude` patterns, mtime-cached. Missing or invalid config excludes nothing extra.
pub fn load_exclude_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).exclude
}
