//! `format_files_flat`: `codegraph_files` as a flat list.

use crate::shared::FileRecord;
use crate::tools::text::locale_compare;

/// The fork's `formatFilesFlat`: a count heading, then one line per file by path (as `localeCompare` orders them),
/// with its language and symbol count unless `include_metadata` is off.
pub fn format_files_flat(files: &[&FileRecord], include_metadata: bool) -> String {
    let mut sorted = files.to_vec();
    sorted.sort_by(|a, b| locale_compare(&a.path, &b.path));
    let mut lines = vec![format!("**Files ({})**", files.len()), String::new()];
    for file in sorted {
        lines.push(if include_metadata {
            format!(
                "- {} ({}, {} symbols)",
                file.path,
                file.language.as_str(),
                file.node_count
            )
        } else {
            format!("- {}", file.path)
        });
    }
    lines.join("\n")
}
