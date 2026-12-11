//! An alias of the default per-project index folder name.

use super::DEFAULT_INDEX_DIR;

/// Kept until the callers in store and in other zones switch to `DEFAULT_INDEX_DIR`; Part B removes it.
pub const DEFAULT_CODEGRAPH_DIR: &str = DEFAULT_INDEX_DIR;
