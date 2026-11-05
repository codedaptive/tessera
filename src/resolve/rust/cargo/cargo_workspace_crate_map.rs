//! `cargo_workspace_crate_map`: a workspace's crate names and the member directories they are in.

use std::sync::Arc;

use super::parse_package_name::parse_package_name;
use super::parse_workspace_members::parse_workspace_members;
use crate::resolve::rust::RustCx;
use crate::resolve::workspace_packages::expand_workspace_glob;

/// Directories a member glob never walks into.
const SKIP_DIRS: [&str; 5] = ["target", "node_modules", ".git", "dist", "build"];

/// The member directories `members` names: a glob (`crates/*`) expanded over the directories on disk, skipping build
/// output and dot directories; each with `\` as `/` and no trailing `/`, once.
fn expand_members(members: &[String], cx: RustCx) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for member in members {
        let globbed = member.contains(['*', '?', '[', ']', '{', '}', '!']);
        let found = if globbed {
            expand_workspace_glob(cx.ctx, member)
                .into_iter()
                .filter(|dir| !dir.split('/').any(|s| SKIP_DIRS.contains(&s) || s.starts_with('.')))
                .collect()
        } else {
            vec![member.clone()]
        };
        for dir in found {
            let cleaned = dir.replace('\\', "/");
            let cleaned = cleaned.strip_suffix('/').unwrap_or(&cleaned).to_string();
            if !out.contains(&cleaned) {
                out.push(cleaned);
            }
        }
    }
    out
}

/// The root manifest's workspace members by crate name, in member order: each package name and, when it has a `-`,
/// its `_` spelling too → the member's directory (the fork's `getCargoWorkspaceCrateMap`). Members without a manifest
/// or a package name are left out; empty without a root `Cargo.toml`. Read once per memo. A glob is expanded as npm
/// workspaces' are (`expand_workspace_glob`, eight levels); the Rust framework's separate map follows the fork's
/// five-level walk.
pub(crate) fn cargo_workspace_crate_map(cx: RustCx) -> Arc<Vec<(String, String)>> {
    if let Some(hit) = cx.memo.crate_map.get("") {
        return hit;
    }
    let mut out: Vec<(String, String)> = Vec::new();
    let root = cx.ctx.read_file("Cargo.toml").unwrap_or_default();
    for dir in expand_members(&parse_workspace_members(&root), cx) {
        let Some(name) = cx.ctx.read_file(&format!("{dir}/Cargo.toml")).and_then(|t| parse_package_name(&t)) else {
            continue;
        };
        let normalized = name.replace('-', "_");
        for key in [name, normalized] {
            match out.iter_mut().find(|(k, _)| *k == key) {
                Some(entry) => entry.1 = dir.clone(),
                None => out.push((key, dir.clone())),
            }
        }
    }
    cx.memo.crate_map.put(String::new(), Arc::new(out))
}
