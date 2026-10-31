//! The identity of a project's index.

/// The physical index of a project as it is now (`read_index_identity`): the `dev:ino` of its `.codegraph`
/// folder and of its `codegraph.db`, and the database's hard-link count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexIdentity {
    pub dir_id: String,
    pub db_id: String,
    pub db_links: u64,
}
