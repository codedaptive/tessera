//! `env_index_folder`: the index folder's name this process's `CODEGRAPH_DIR` sets. No sibling test: it is one call
//! over `index_folder_from`, whose tests carry the rule, and the process env is shared by every test thread, so a
//! unit test never sets it.

use crate::discover::index_folder_from;

/// `index_folder_from` on this process's `CODEGRAPH_DIR`.
pub(crate) fn env_index_folder() -> String {
    index_folder_from(std::env::var_os("CODEGRAPH_DIR").as_deref())
}
