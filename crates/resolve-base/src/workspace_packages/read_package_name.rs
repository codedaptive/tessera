//! `read_package_name`: the `name` of the package in a directory.

use crate::resolve::context::ResolutionContext;
use crate::resolve::jsonc::{read_jsonc_file, OrderedJson};
use crate::resolve::paths::join_path;

/// The non-empty `name` field of `<dir>/package.json`; `None` when the manifest is missing, unreadable or nameless.
pub(super) fn read_package_name(ctx: &dyn ResolutionContext, dir: &str) -> Option<String> {
    let pkg = read_jsonc_file(ctx, &join_path(dir, "package.json"))?;
    pkg.get("name")
        .and_then(OrderedJson::as_str)
        .filter(|n| !n.is_empty())
        .map(String::from)
}
