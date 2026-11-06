//! `read_npm_path_deps`: the dependencies a package.json takes from a path.

use crate::resolve::context::ResolutionContext;
use crate::resolve::jsonc::{read_jsonc_file, OrderedJson};

const FIELDS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];

/// The `file:`, `link:` and `portal:` target of a dependency value; `None` for a registry version or a blank path.
fn path_target(value: &str) -> Option<&str> {
    let rest = ["file:", "link:", "portal:"]
        .iter()
        .find_map(|scheme| value.trim().strip_prefix(scheme))?;
    let rest = rest.trim();
    (!rest.is_empty()).then_some(rest)
}

/// A package.json's path dependencies from every dependency field, as (name, target as written).
pub(super) fn read_npm_path_deps(
    ctx: &dyn ResolutionContext,
    manifest: &str,
) -> Vec<(String, String)> {
    let Some(pkg) = read_jsonc_file(ctx, manifest) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for field in FIELDS {
        for (name, value) in pkg
            .get(field)
            .and_then(OrderedJson::entries)
            .unwrap_or_default()
        {
            if let Some(target) = value.as_str().and_then(path_target) {
                out.push((name.clone(), target.to_string()));
            }
        }
    }
    out
}
