//! `BatchOp`: one call a sync batch holds until `commit`.

use ::shared::Node;

/// A `replace_file` or `remove_file` call of the open batch, kept in call order and replayed by `commit`
/// (`replay_batch`) inside the sidecar's transaction.
pub(super) enum BatchOp {
    /// The file at `path` now holds exactly `nodes` (one node per id, `unique_nodes`).
    Replace { path: String, nodes: Vec<Node> },
    /// The file at `path` is no longer indexed.
    Remove { path: String },
}
