//! `BuildAsk`: an `ensure` the client sends again to a new builder.

/// The call's path, the session anchor it carried (a plain directory is built at the anchor, not at the path) and
/// the index folder it named (None: the default folder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BuildAsk {
    pub(super) project_path: String,
    pub(super) anchor_root: Option<String>,
    pub(super) folder: Option<String>,
}
