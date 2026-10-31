//! `GlobSegment`: one folder segment of a workspace glob.

use regex::Regex;

/// A glob's folder segment: literal text, a pattern with `*`, `?` or `{a,b}` within one folder name, or `**` across
/// folders.
#[derive(Debug)]
pub(super) struct GlobSegment {
    pub text: String,
    /// `**`: any number of folders, none included.
    pub globstar: bool,
    /// The segment has a wildcard (`**` or a pattern).
    pub wildcard: bool,
    /// The pattern as a regex over one folder name; `None` for literal text and `**`.
    pub re: Option<Regex>,
}
