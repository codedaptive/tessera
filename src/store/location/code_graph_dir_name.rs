//! `code_graph_dir_name`: the data directory name `CODEGRAPH_DIR` asks for (the fork's `codeGraphDirName`).

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::data_dir_names::DEFAULT_CODEGRAPH_DIR;

/// The data directory name for `configured`, the value of `CODEGRAPH_DIR` (or `None` when it is not set). Empty
/// or blank means the default `.codegraph`. A value that is not one plain folder name (`.`, anything with `..`, a
/// `/` or `\`, or an absolute path) is ignored, with one warning per process on stderr, so the index is never
/// written outside the project or into its root. stdout is left alone: it is the MCP protocol channel.
pub(super) fn code_graph_dir_name(configured: Option<&str>) -> String {
    static WARNED: AtomicBool = AtomicBool::new(false);
    let Some(raw) = configured.map(str::trim).filter(|raw| !raw.is_empty()) else {
        return DEFAULT_CODEGRAPH_DIR.to_string();
    };
    let invalid = raw == "."
        || raw.contains("..")
        || raw.contains('/')
        || raw.contains('\\')
        || Path::new(raw).is_absolute();
    if !invalid {
        return raw.to_string();
    }
    if !WARNED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "[codegraph] Ignoring invalid CODEGRAPH_DIR=\"{raw}\" — it must be a plain directory name (no path \
             separators, no \"..\", not absolute). Using \"{DEFAULT_CODEGRAPH_DIR}\"."
        );
    }
    DEFAULT_CODEGRAPH_DIR.to_string()
}
