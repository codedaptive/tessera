//! Discovery settings from one coherent project configuration snapshot.

use std::path::Path;

use crate::extract::ScanConfig;

use super::load_parsed_config::load_parsed_config;

/// The four discovery settings from a single validated, mtime-cached snapshot, with owned outputs.
/// Missing, unreadable or malformed config is `ScanConfig::default()`.
pub fn load_scan_config(root: &Path) -> ScanConfig {
    let config = load_parsed_config(root);
    ScanConfig {
        include: config.include,
        exclude: config.exclude,
        include_ignored: config.include_ignored,
        overrides: config.extensions,
    }
}
