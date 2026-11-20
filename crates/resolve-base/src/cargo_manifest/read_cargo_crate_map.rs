//! `read_cargo_crate_map`: a workspace's crate names and the member directories they are in.

use super::expand_rust_members::expand_rust_members;
use super::parse_package_name::parse_package_name;
use super::parse_workspace_members::parse_workspace_members;
use crate::context::ResolutionContext;

/// The workspace crate map, matching the fork's `readCargoWorkspaceCrateMap` (frameworks/cargo-workspace.ts:259 at
/// 4fdda779). Members follow the five-level picomatch DFS, in discovery order. Each package name and its distinct `_`
/// spelling map to the member directory; setting an alias preserves its insertion position. Missing manifests and
/// missing or empty package names are skipped. Empty without a root manifest.
pub fn read_cargo_crate_map(ctx: &dyn ResolutionContext) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let root = ctx.read_file("Cargo.toml").unwrap_or_default();
    for dir in expand_rust_members(&parse_workspace_members(&root), ctx) {
        let Some(name) = ctx.read_file(&format!("{dir}/Cargo.toml"))
            .and_then(|t| parse_package_name(&t))
            .filter(|name| !name.is_empty())
        else {
            continue;
        };
        for key in
            std::iter::once(name.clone()).chain(name.contains('-').then(|| name.replace('-', "_")))
        {
            match out.iter_mut().find(|(k, _)| *k == key) {
                Some(entry) => entry.1 = dir.clone(),
                None => out.push((key, dir.clone())),
            }
        }
    }
    out
}
