//! `GitignoreRules`: a set of gitignore-syntax patterns matched as the fork's npm `ignore` matcher matches them.

use ::ignore::gitignore::Gitignore;

/// Patterns in gitignore syntax, rooted at the path they are matched against, built by `from_lines`. Matching is
/// case-insensitive, braces are literal, a line that does not compile is dropped, and a path under an ignored folder
/// stays ignored (`ignores`, `unignores`): what the fork's npm `ignore` matcher does on these points.
pub(in crate::extract::discover) struct GitignoreRules {
    pub(in crate::extract::discover) matcher: Gitignore,
}
