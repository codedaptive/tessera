//! `read_workspace_globs`: the workspace patterns a project declares.

use super::parse_pnpm_packages::parse_pnpm_packages;
use crate::resolve::context::ResolutionContext;
use crate::resolve::jsonc::{read_jsonc_file, OrderedJson};

fn strings(list: &OrderedJson) -> Vec<String> {
    list.as_array()
        .unwrap_or_default()
        .iter()
        .filter_map(|w| w.as_str().map(String::from))
        .collect()
}

/// The root package.json's `workspaces` (an array, or Yarn's `{ packages: [...] }`), then the `packages:` list of
/// `pnpm-workspace.yaml`.
pub(super) fn read_workspace_globs(ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(workspaces) = read_jsonc_file(ctx, "package.json")
        .as_ref()
        .and_then(|p| p.get("workspaces"))
    {
        out.extend(strings(workspaces));
        if let Some(packages) = workspaces.get("packages") {
            out.extend(strings(packages));
        }
    }
    if let Some(yaml) = ctx.read_file("pnpm-workspace.yaml") {
        out.extend(parse_pnpm_packages(&yaml));
    }
    out
}
