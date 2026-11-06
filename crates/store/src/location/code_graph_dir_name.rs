//! `code_graph_dir_name`: the data directory name `CODEGRAPH_DIR` asks for (the fork's `codeGraphDirName`).

use super::configured_code_graph_dir_name::configured_code_graph_dir_name;

/// The configured default directory name, reading `CODEGRAPH_DIR` on every call. Unset or non-UTF-8 values
/// count as unset; empty or blank values use `.codegraph`. Invalid folder names use the same default and
/// warn once per process on stderr. This does not apply the per-project WSL directory selection.
pub fn code_graph_dir_name() -> String {
    let configured = std::env::var("CODEGRAPH_DIR").ok();
    configured_code_graph_dir_name(configured.as_deref())
}
