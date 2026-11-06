//! Gitignored directories whose embedded repositories the project opts into discovery.

use std::path::Path;

use super::load_parsed_config::load_parsed_config;

/// Owned, trimmed `includeIgnored` patterns, mtime-cached. Empty means ignored embedded repos stay out.
pub fn load_include_ignored_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).include_ignored
}
