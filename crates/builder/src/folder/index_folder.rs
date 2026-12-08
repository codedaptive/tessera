//! `index_folder`: the data-folder name to give store's `_in` forms for a request's folder. Its sibling test covers
//! only a named folder: the default row reads this process's `CODEGRAPH_DIR`, and the process env is shared by every
//! test thread, so a unit test never sets it.

use super::named_folder;

/// The request's folder (`named_folder`), else this process's `CODEGRAPH_DIR` (a value that is not valid UTF-8
/// counts as unset), as store's forms without `_in` read it, so the default folder resolves exactly as they do. The
/// one place builder reads `CODEGRAPH_DIR`.
pub(crate) fn index_folder(folder: Option<&str>) -> Option<String> {
    named_folder(folder).map(str::to_owned).or_else(|| std::env::var("CODEGRAPH_DIR").ok())
}
