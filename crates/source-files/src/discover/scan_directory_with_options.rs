//! `scan_directory_with_options`: source discovery with synchronous progress and unsupported-file counts.

use std::path::Path;

use crate::discover::git_visible_files;
use crate::discover::scan_directory_walk;
use crate::discover::tally_skip;
use crate::discover::ScanConfig;
use crate::discover::ScanSkipStats;
use crate::is_source_file;

/// The same discovery as `scan_directory`, with optional synchronous progress and caller-owned skip counts.
/// Progress runs immediately on acceptance with a count starting at one for each invocation and a root-relative,
/// `/`-separated path. It follows git's first-seen listing order or the fallback's unsorted `read_dir` walk order.
/// Only visible files rejected by `is_source_file` with a nonempty `path.extname` contribute to `stats`; existing
/// entries accumulate without being reset. Ignored or excluded files do not contribute.
/// To match the fork's loop boundary, the fallback's final `include` union adds no progress events or counts;
/// a file accepted during the walk is still reported there. Git-side includes are part of the acceptance loop.
pub fn scan_directory_with_options(
    root: &Path,
    config: &ScanConfig,
    mut on_progress: Option<&mut dyn FnMut(usize, &str)>,
    mut stats: Option<&mut ScanSkipStats>,
) -> Vec<String> {
    let Some(visible) = git_visible_files(root, config) else {
        return scan_directory_walk(root, config, on_progress, stats);
    };
    let mut files = Vec::new();
    for file in visible {
        if !is_source_file(&file, Some(&config.overrides), Some(root)) {
            tally_skip(stats.as_deref_mut(), &file);
            continue;
        }
        files.push(file);
        if let Some(progress) = on_progress.as_deref_mut() {
            progress(files.len(), &files[files.len() - 1]);
        }
    }
    files
}
