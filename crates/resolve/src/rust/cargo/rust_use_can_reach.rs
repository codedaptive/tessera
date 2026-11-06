//! `rust_use_can_reach`: can a `use` path from these roots name this candidate, by its crate?

use std::collections::BTreeSet;

use super::rust_crate_dir_of::rust_crate_dir_of;
use super::rust_crate_graph_of::rust_crate_graph_of;
use crate::resolve::rust::RustCx;
use crate::resolve::types::UnresolvedRef;
use crate::shared::Node;

/// Whether a `use` path from one of `roots` (the first segments of the paths that bind the name) can name
/// `candidate`, by its crate (the fork's `rustUseCanReach`). A path from a crate the file's own manifest depends on
/// (`use tokio_test::task::spawn`), or from its own crate's name, names that crate's item or one it re-exports from a
/// crate its `[dependencies]` name, in turn; `crate::`, `self::` and `super::` start from the file's own crate. Any
/// other root (a module, a crate from outside the project), and a file in no crate the manifests name, say nothing:
/// true.
pub(crate) fn rust_use_can_reach(roots: &BTreeSet<String>, candidate: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    let graph = rust_crate_graph_of(cx);
    let (Some(at), Some(own)) = (rust_crate_dir_of(&candidate.file_path, &graph), rust_crate_dir_of(&r.file_path, &graph)) else {
        return true;
    };
    let Some(krate) = graph.crates.get(&own) else {
        return true;
    };
    roots.iter().any(|root| {
        let from = if matches!(root.as_str(), "crate" | "self" | "super") || *root == krate.name {
            Some(&own)
        } else {
            krate.keys.get(root)
        };
        from.is_none_or(|from| graph.reach.get(from).is_some_and(|reach| reach.contains(&at)))
    })
}
