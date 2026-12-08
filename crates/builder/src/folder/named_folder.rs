//! `named_folder`: the folder name a request carries, if it carries one.

/// `folder` trimmed; None when it is absent or blank, which means the default folder.
pub(crate) fn named_folder(folder: Option<&str>) -> Option<&str> {
    folder.map(str::trim).filter(|name| !name.is_empty())
}
