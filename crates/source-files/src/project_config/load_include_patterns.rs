//! First-party paths to force into discovery despite `.gitignore`.

use std::path::Path;

use super::load_parsed_config::load_parsed_config;

/// Owned, trimmed `include` patterns, mtime-cached. Missing or invalid config forces nothing in.
/// Discovery still applies built-in exclusions and explicit `exclude` patterns.
pub fn load_include_patterns(root: &Path) -> Vec<String> {
    load_parsed_config(root).include
}
