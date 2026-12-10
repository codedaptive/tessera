//! `ScanSkipStats`: caller-owned counts of the paths discovery leaves out.

use std::collections::HashMap;

/// Caller-owned counts of the paths a scan leaves out: `unsupported_by_extension` for visible files rejected by
/// `is_source_file`, and `ignored_paths` for paths something ignores. Scans add to both without resetting them.
#[derive(Debug, Default)]
pub struct ScanSkipStats {
    /// Visible files rejected by `is_source_file`, after visibility and exclusion checks. Keys use lowercase Node
    /// `path.extname` suffixes, including the leading dot: `.env` contributes nothing, `.env.local` uses `.local`,
    /// and `notes.` uses `.`.
    pub unsupported_by_extension: HashMap<String, usize>,
    /// The paths the scan leaves out because something ignores them: `.gitignore`, the built-in defaults, git's
    /// `info/exclude` and `core.excludesFile`, or the project's `exclude`. A folder matched as a folder counts once,
    /// with nothing below it counted. `.git`, index folders and broken symlinks never count, nor does a path the
    /// index holds after all (`include`, `include_ignored`). On a root git lists, the root repo's and each
    /// embedded repo's or submodule's ignored listing is read. Inside an embedded repo the walk also counts a path a
    /// root rule matches, while git counts what that repo's own rules match: the fork's split (fork
    /// index.ts:2005-2135 for the walk, :682-686 and :1155-1158 for git).
    pub ignored_paths: usize,
}
