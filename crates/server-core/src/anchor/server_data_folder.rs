//! `server_data_folder`: the data-folder name the server process's own `CODEGRAPH_DIR` names.

/// The data-folder name the server process's own `CODEGRAPH_DIR` names, read on every call; a value that is not
/// valid UTF-8 counts as unset, as the store's `code_graph_dir` reads it.
pub(crate) fn server_data_folder() -> Option<String> {
    std::env::var("CODEGRAPH_DIR").ok()
}
