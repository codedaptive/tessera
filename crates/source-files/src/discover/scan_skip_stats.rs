//! `ScanSkipStats`: caller-owned counts of the paths discovery leaves out.

use std::collections::HashMap;

/// Caller-owned counts of the paths a scan leaves out: `unsupported_by_extension` for visible files rejected by
/// `is_source_file`, and `ignored_paths` for paths something ignores. Scans add to every field without resetting it.
///
/// Spec rule 46 splits both counts into code and data, so `passed_over_code + passed_over_data` is the total of
/// `unsupported_by_extension` and `ignored_code + ignored_data` is `ignored_paths`. A passed-over file, and an ignored
/// file, is code when `is_code_file` says so. An ignored folder is data when a built-in default pattern
/// (`default_ignore_patterns`: `node_modules`, `target`, `vendor` and the rest) matches it, even if a user rule matches
/// it too, and code when only the user's `.gitignore`, git's `info/exclude` and `core.excludesFile`, or the project's
/// `exclude` match it. Under a pruned folder that leads to a held file, and so is counted entry by entry, each file
/// goes by its own extension and each sub-folder takes that pruned ancestor's side.
#[derive(Debug, Default)]
pub struct ScanSkipStats {
    /// Visible files rejected by `is_source_file`, after visibility and exclusion checks. Keys use lowercase Node
    /// `path.extname` suffixes, including the leading dot: `.env` contributes nothing, `.env.local` uses `.local`,
    /// and `notes.` uses `.`. Split into `passed_over_code` and `passed_over_data`.
    pub unsupported_by_extension: HashMap<String, usize>,
    /// The paths the scan leaves out because something ignores them: `.gitignore`, the built-in defaults, git's
    /// `info/exclude` and `core.excludesFile`, or the project's `exclude`. A folder matched as a folder counts once,
    /// with nothing below it counted. `.git`, index folders and broken symlinks never count, nor does a path the
    /// index holds after all (`include`, `include_ignored`). On a root git lists, the root repo's and each
    /// embedded repo's or submodule's ignored listing is read. Inside an embedded repo the walk also counts a path a
    /// root rule matches, while git counts what that repo's own rules match: the fork's split (fork
    /// index.ts:2005-2135 for the walk, :682-686 and :1155-1158 for git).
    /// Split into `ignored_code` and `ignored_data`.
    pub ignored_paths: usize,
    /// The files counted in `unsupported_by_extension` that are source files under rule 46 (`is_code_file`).
    pub passed_over_code: usize,
    /// The files counted in `unsupported_by_extension` that are data, config, markup or prose under rule 46.
    pub passed_over_data: usize,
    /// The paths counted in `ignored_paths` on rule 46's code side: a code file, or a folder no default pattern
    /// matches.
    pub ignored_code: usize,
    /// The paths counted in `ignored_paths` on rule 46's data side: a file that is not code, or a folder a default
    /// pattern matches.
    pub ignored_data: usize,
}
