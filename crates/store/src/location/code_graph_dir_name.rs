//! `code_graph_dir_name`: alias of `index_dir_name`.

use super::index_dir_name::index_dir_name;

/// Alias of `index_dir_name`, kept until the callers in other zones switch; Part B2 removes it.
pub fn code_graph_dir_name() -> String {
    index_dir_name()
}
