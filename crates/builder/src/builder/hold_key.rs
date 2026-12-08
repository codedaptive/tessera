//! `HoldKey`: what the builder keys a hold, and a root's jobs, by (SPEC rule 39).

/// One root's index in one folder: `root` as `root_key` names it, and the folder name the request carried as
/// `folder_key` gives it (None for the default folder). One root's indexes under two folder names have two keys, so they never share a hold.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct HoldKey {
    pub(crate) root: String,
    pub(crate) folder: Option<String>,
}
