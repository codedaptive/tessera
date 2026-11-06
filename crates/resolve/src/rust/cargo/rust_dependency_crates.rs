//! `rust_dependency_crates`: the crates the project's manifests depend on.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::cargo_workspace_crate_map::cargo_workspace_crate_map;
use super::rust_manifest_dependencies::rust_manifest_dependencies;
use super::rust_project_crates::rust_project_crates;
use crate::resolve::rust::RustCx;

/// The crates the root manifest and the workspace members' manifests depend on, of any kind, by the name code writes
/// them (`futures_util`), less the project's own (the fork's `rustDependencyCrates`).
pub(crate) fn rust_dependency_crates(cx: RustCx) -> Arc<BTreeSet<String>> {
    if let Some(hit) = cx.memo.crate_names.get("dependencies") {
        return hit;
    }
    let mut manifests = BTreeSet::from(["Cargo.toml".to_string()]);
    manifests.extend(cargo_workspace_crate_map(cx).iter().map(|(_, dir)| format!("{dir}/Cargo.toml")));
    let mut deps = BTreeSet::new();
    for manifest in &manifests {
        let text = cx.ctx.read_file(manifest).unwrap_or_default();
        deps.extend(rust_manifest_dependencies(&text).into_iter().map(|d| d.key));
    }
    for own in rust_project_crates(cx).iter() {
        deps.remove(own);
    }
    cx.memo.crate_names.put("dependencies".into(), Arc::new(deps))
}
