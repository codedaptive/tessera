//! `ignored_is_code`: which side of spec rule 46's split an ignored path counts on.

use crate::is_code_file;

/// Whether an ignored path counts as `ignored_code` rather than `ignored_data`. A folder (`rel` ends in `/`) is data
/// when one of the built-in default patterns matches it (`folder_by_default`) and code when only the user's or the
/// project's rules do; a file goes by its own extension (`is_code_file`). This is the one place the folder side is
/// decided, so a different ruling changes this function alone.
pub(in crate::discover) fn ignored_is_code(rel: &str, folder_by_default: bool) -> bool {
    if rel.ends_with('/') {
        return !folder_by_default;
    }
    is_code_file(rel)
}
