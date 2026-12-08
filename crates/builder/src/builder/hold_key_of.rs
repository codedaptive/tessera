//! `HoldKey::of`: the hold key of a root and a request's folder.

use std::path::Path;

use super::hold_key::HoldKey;
use super::root_key::root_key;
use crate::folder::folder_key;

impl HoldKey {
    /// `root` by `root_key`, however it is spelled, and `folder` by `folder_key` (trimmed; blank, or a name that
    /// resolves to the default folder's, is the default folder, None).
    pub(crate) fn of(root: &Path, folder: Option<&str>) -> HoldKey {
        HoldKey { root: root_key(root), folder: folder_key(root, folder) }
    }
}
