//! `ScanConfig`: the project settings discovery takes.

use std::collections::HashMap;

use crate::shared::Language;

/// The parts of a project's `codegraph.json` discovery reads, passed in by the caller (loading the file is not
/// discovery's job). All empty is the zero-config default. Patterns are gitignore syntax, matched case-insensitively
/// against root-relative paths, as the fork's matchers are.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanConfig {
    /// `include`: first-party source forced into the index even when `.gitignore` drops it. Never a default-ignored
    /// folder, never past `exclude`.
    pub include: Vec<String>,
    /// `exclude`: paths kept out even when tracked, everywhere, embedded repos included. Wins over everything.
    pub exclude: Vec<String>,
    /// `includeIgnored`: gitignored folders whose embedded git repos are indexed all the same.
    pub include_ignored: Vec<String>,
    /// `extensions`: extra extension to language mappings (lowercase, with the dot), which also make a file a source.
    pub overrides: HashMap<String, Language>,
}
