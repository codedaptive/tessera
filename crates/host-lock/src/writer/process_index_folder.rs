//! The index folder this process names for itself. No sibling test: one would read or set process env, so it is
//! not a unit test.

/// The process's own `CODEGRAPH_DIR`, read raw on every call exactly as the store's `database_path` and
/// `code_graph_dir` read it: unset or not valid UTF-8 gives None; nothing is trimmed or checked here, since the
/// store's `database_path_in` and `code_graph_dir_in` apply the naming policy (including the WSL default for None).
pub fn process_index_folder() -> Option<String> {
    std::env::var("CODEGRAPH_DIR").ok()
}
