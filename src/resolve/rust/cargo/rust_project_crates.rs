//! `rust_project_crates`: the project's own crate names.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::cargo_workspace_crate_map::cargo_workspace_crate_map;
use super::parse_package_name::parse_package_name;
use crate::resolve::rust::RustCx;

/// The project's own crate names as code writes them (`tokio`, `tokio_util`): the root manifest's package and the
/// workspace's members (the fork's `rustProjectCrates`). The manifests are no indexed files; they are read from disk.
pub(crate) fn rust_project_crates(cx: RustCx) -> Arc<BTreeSet<String>> {
    if let Some(hit) = cx.memo.crate_names.get("project") {
        return hit;
    }
    let mut crates = BTreeSet::new();
    if let Some(root) = cx.ctx.read_file("Cargo.toml").and_then(|t| parse_package_name(&t)) {
        crates.insert(root.replace('-', "_"));
    }
    for (name, _) in cargo_workspace_crate_map(cx).iter() {
        crates.insert(name.replace('-', "_"));
    }
    cx.memo.crate_names.put("project".into(), Arc::new(crates))
}
